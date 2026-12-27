use super::{
    Error,
    error::{
        ChangedSnafu, CleanupSnafu, ContainedSnafu, IncompleteSnafu,
        LinksSnafu, MetadataSnafu, MountSnafu, MovedSnafu,
        OpenedSnafu, OutsideSnafu, RemoveSnafu, RetainedSnafu,
        StageSnafu, WalkSnafu,
    },
    stage,
};
use rustix::fs::{AtFlags, CWD, StatxFlags, StatxTimestamp, statx};
use snafu::{IntoError, OptionExt, ResultExt, ensure};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    path::{Path, PathBuf},
};

// what the source looked like when the job was planned, so nothing gets
// removed if it changed while GnuPG was reading it
pub struct Source {
    _entries: BTreeMap<PathBuf, Entry>,
}

#[derive(Clone, Copy)]
pub struct Removal<'a> {
    pub path: &'a Path,
    pub directory: bool,
    pub output: &'a Path,
}

#[derive(PartialEq, Eq)]
struct Entry {
    _mount: u64,
    _inode: u64,
    _size: u64,
    _mode: u16,
    _links: u32,
    _modified: Timestamp,
    _changed: Timestamp,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Timestamp {
    _seconds: i64,
    _nanoseconds: u32,
}

struct Target<'a> {
    _path: &'a Path,
    _directory: bool,
}

struct Parking<'a> {
    _parked: &'a Path,
    _path: &'a Path,
    _holder: &'a Path,
}

const METADATA: StatxFlags =
    StatxFlags::BASIC_STATS.union(StatxFlags::MNT_ID);

const FORMAT: u16 = 0o170_000;

const DIRECTORY: u16 = 0o040_000;

impl Source {
    pub fn capture(
        path: &Path,
        directory: bool,
    ) -> Result<Self, Error> {
        let root = _entry(path)?;
        ensure!(
            root._mount == _entry(stage::parent(path))?._mount,
            MountSnafu { path }
        );
        let mut entries = BTreeMap::new();
        if directory {
            _children(path, &mut entries)?;
        }
        entries.insert(PathBuf::new(), root);
        let source = Self { _entries: entries };
        source._links()?;
        Ok(source)
    }

    pub fn open(&self, path: &Path) -> Result<File, Error> {
        let file = stage::open(path)?;
        let current = statx(&file, "", AtFlags::EMPTY_PATH, METADATA)
            .context(MetadataSnafu { path })?;
        let current = _metadata(&current, path)?;
        ensure!(
            self._entries.get(Path::new("")) == Some(&current),
            OpenedSnafu { path }
        );
        Ok(file)
    }

    pub fn remove(self, removal: Removal<'_>) -> Result<(), Error> {
        let Removal {
            path,
            directory,
            output,
        } = removal;
        self._remove(&Target {
            _path: path,
            _directory: directory,
        })
        .map_err(|error| {
            RemoveSnafu { output, path }.into_error(Box::new(error))
        })
    }

    // the source is parked under a private name first, so a writer that
    // races the check can't slip changes in before the delete
    fn _remove(mut self, target: &Target<'_>) -> Result<(), Error> {
        let path = target._path;
        let current = Self::capture(path, target._directory)?;
        ensure!(
            self._entries == current._entries,
            ChangedSnafu { path }
        );
        let parent = stage::parent(path);
        let stage = tempfile::Builder::new()
            .prefix(".gpgyx-source-")
            .tempdir_in(parent)
            .context(StageSnafu { path })?;
        let parked = stage.path().join("source");
        stage::rename(path, &parked)?;
        let holder = stage.keep();
        let checked = self._parked(&Target {
            _path: &parked,
            _directory: target._directory,
        });
        if let Err(error) = checked {
            let parking = Parking {
                _parked: &parked,
                _path: path,
                _holder: &holder,
            };
            return _restore(&parking, error);
        }
        _delete(&parked, target._directory)?;
        fs::remove_dir(&holder)
            .context(CleanupSnafu { path: &holder })?;
        stage::sync(parent)
    }

    // renaming bumps the root's ctime, everything else must match
    fn _parked(&mut self, target: &Target<'_>) -> Result<(), Error> {
        let path = target._path;
        let current = Self::capture(path, target._directory)?;
        let root = Path::new("");
        let moved =
            current._entries.get(root).map(|entry| entry._changed);
        if let Some(changed) = moved
            && let Some(entry) = self._entries.get_mut(root)
        {
            entry._changed = changed;
        }
        ensure!(
            self._entries == current._entries,
            MovedSnafu { path }
        );
        Ok(())
    }

    fn _links(&self) -> Result<(), Error> {
        let mut counts = BTreeMap::<u64, u32>::new();
        let linked = self._entries.values().filter(|entry| {
            entry._links > 1 && entry._mode & FORMAT != DIRECTORY
        });
        for entry in linked {
            let count = counts.entry(entry._inode).or_default();
            *count = count.saturating_add(1);
        }
        for (name, entry) in &self._entries {
            let outside = counts
                .get(&entry._inode)
                .is_some_and(|count| *count != entry._links);
            ensure!(!outside, LinksSnafu { path: name });
        }
        Ok(())
    }
}

fn _children(
    root: &Path,
    entries: &mut BTreeMap<PathBuf, Entry>,
) -> Result<(), Error> {
    let mount = _entry(root)?._mount;
    for child in file_tree::walk(root) {
        let child = child.context(WalkSnafu { path: root })?;
        let name = child
            .path()
            .strip_prefix(root)
            .ok()
            .context(OutsideSnafu { path: child.path() })?;
        if name.as_os_str().is_empty() {
            continue;
        }
        let entry = _entry(child.path())?;
        ensure!(
            entry._mount == mount,
            ContainedSnafu { path: child.path() }
        );
        entries.insert(name.to_path_buf(), entry);
    }
    Ok(())
}

// parking failed, so the source goes back where it was
fn _restore(
    parking: &Parking<'_>,
    error: Error,
) -> Result<(), Error> {
    let Parking {
        _parked: parked,
        _path: path,
        _holder: holder,
    } = *parking;
    if let Err(restore) = stage::rename(parked, path) {
        return Err(RetainedSnafu {
            parked,
            restore: Box::new(restore),
        }
        .into_error(Box::new(error)));
    }
    fs::remove_dir(holder).context(CleanupSnafu { path: holder })?;
    Err(error)
}

fn _delete(parked: &Path, directory: bool) -> Result<(), Error> {
    if directory {
        fs::remove_dir_all(parked)
    } else {
        fs::remove_file(parked)
    }
    .context(CleanupSnafu { path: parked })
}

fn _entry(path: &Path) -> Result<Entry, Error> {
    let stat = statx(CWD, path, AtFlags::SYMLINK_NOFOLLOW, METADATA)
        .context(MetadataSnafu { path })?;
    _metadata(&stat, path)
}

fn _metadata(
    stat: &rustix::fs::Statx,
    path: &Path,
) -> Result<Entry, Error> {
    ensure!(
        StatxFlags::from_bits_retain(stat.stx_mask)
            .contains(METADATA),
        IncompleteSnafu { path }
    );
    Ok(Entry {
        _mount: stat.stx_mnt_id,
        _inode: stat.stx_ino,
        _size: stat.stx_size,
        _mode: stat.stx_mode,
        _links: stat.stx_nlink,
        _modified: Timestamp::_from(stat.stx_mtime),
        _changed: Timestamp::_from(stat.stx_ctime),
    })
}

impl Timestamp {
    const fn _from(stamp: StatxTimestamp) -> Self {
        Self {
            _seconds: stamp.tv_sec,
            _nanoseconds: stamp.tv_nsec,
        }
    }
}
