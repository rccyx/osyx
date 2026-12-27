use super::{
    Error,
    error::{
        ArchiveSnafu, EntrySnafu, InspectSnafu, OutsideSnafu,
        PackSnafu, ParentSnafu, PathSnafu, RepeatedSnafu, RootSnafu,
        ShiftedSnafu, StageSnafu, TargetSnafu, UnlinkedSnafu,
        UnsupportedSnafu, WalkSnafu,
    },
    stage,
};
use crate::gpg;
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Seek, Write},
    os::unix::fs::MetadataExt,
    path::{Component, Path, PathBuf},
};
use tar::{Builder, EntryType, Header};

pub struct ArchiveTarget<'a> {
    pub source: File,
    pub destination: &'a Path,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Inode {
    _device: u64,
    _number: u64,
}

struct Packer<W: Write> {
    _archive: Builder<W>,
    _links: BTreeMap<Inode, PathBuf>,
}

struct Member<'a> {
    _path: &'a Path,
    _name: PathBuf,
}

const ROOT: &str = "directory";

// the preview lists names, a thousand is more than a screen holds
const NAMES: usize = 1000;

pub fn pack(source: &Path, output: impl Write) -> Result<(), Error> {
    let metadata = source
        .symlink_metadata()
        .context(InspectSnafu { path: source })?;
    ensure!(metadata.is_dir(), ShiftedSnafu { path: source });
    let mut archive = Builder::new(output);
    archive.follow_symlinks(false);
    let mut packer = Packer {
        _archive: archive,
        _links: BTreeMap::new(),
    };
    for entry in file_tree::walk(source) {
        let entry = entry.context(WalkSnafu { path: source })?;
        let path = entry.path();
        let relative = path
            .strip_prefix(source)
            .ok()
            .context(OutsideSnafu { path })?;
        let member = Member {
            _path: path,
            _name: Path::new(ROOT).join(relative),
        };
        let kind =
            entry.file_type().context(UnsupportedSnafu { path })?;
        ensure!(
            kind.is_file() || kind.is_dir() || kind.is_symlink(),
            UnsupportedSnafu { path }
        );
        if kind.is_file() && packer._linked(&member)? {
            continue;
        }
        packer
            ._archive
            .append_path_with_name(path, &member._name)
            .context(PackSnafu { path })?;
    }
    packer._archive.finish().context(PackSnafu { path: source })
}

// unpacks into a sibling first so a cancelled or broken archive never
// leaves a half-restored directory at the destination
pub fn restore(
    target: ArchiveTarget<'_>,
    check: impl Fn() -> Result<(), gpg::Error>,
) -> Result<(), Error> {
    let ArchiveTarget {
        mut source,
        destination,
    } = target;
    let parent = stage::parent(destination);
    let temporary = tempfile::tempdir_in(parent)
        .context(StageSnafu { path: destination })?;
    _entries(&mut tar::Archive::new(&mut source), |_| Ok(check()?))?;
    source.rewind().context(ArchiveSnafu)?;
    tar::Archive::new(source)
        .unpack(temporary.path())
        .context(ArchiveSnafu)?;
    check()?;
    let root = temporary.path().join(ROOT);
    for entry in file_tree::walk(&root) {
        check()?;
        let entry = entry.context(WalkSnafu { path: &root })?;
        let durable = entry
            .file_type()
            .is_some_and(|kind| kind.is_file() || kind.is_dir());
        if durable {
            stage::sync(entry.path())?;
        }
    }
    check()?;
    stage::rename(&root, destination)?;
    stage::sync(parent)
}

pub fn names(source: impl Read) -> Result<String, Error> {
    let mut archive = tar::Archive::new(source);
    let mut names = Vec::new();
    _entries(&mut archive, |path| {
        if names.len() < NAMES {
            let name = path.strip_prefix(ROOT).unwrap_or(path);
            names.push(name.to_string_lossy().into_owned());
        }
        Ok(())
    })?;
    Ok(names.join("\n"))
}

impl<W: Write> Packer<W> {
    // a second path to an inode already archived goes in as a hard link
    fn _linked(
        &mut self,
        member: &Member<'_>,
    ) -> Result<bool, Error> {
        let path = member._path;
        let metadata =
            fs::metadata(path).context(InspectSnafu { path })?;
        if metadata.nlink() <= 1 {
            return Ok(false);
        }
        let inode = Inode {
            _device: metadata.dev(),
            _number: metadata.ino(),
        };
        let Some(target) = self._links.get(&inode) else {
            self._links.insert(inode, member._name.clone());
            return Ok(false);
        };
        let mut header = Header::new_gnu();
        header.set_metadata(&metadata);
        header.set_entry_type(EntryType::Link);
        header.set_size(0);
        self._archive
            .append_link(&mut header, &member._name, target)
            .context(PackSnafu { path })?;
        Ok(true)
    }
}

fn _entries(
    archive: &mut tar::Archive<impl Read>,
    mut visit: impl FnMut(&Path) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut paths = BTreeMap::new();
    for entry in archive.entries().context(ArchiveSnafu)? {
        let entry = entry.context(ArchiveSnafu)?;
        let path = entry.path().context(ArchiveSnafu)?.into_owned();
        _validate(&path)?;
        let kind = entry.header().entry_type();
        ensure!(_supported(kind), EntrySnafu { path });
        if kind.is_hard_link() {
            let target = entry
                .link_name()
                .context(ArchiveSnafu)?
                .context(UnlinkedSnafu { path: &path })?;
            _target(&paths, &target)?;
        }
        visit(&path)?;
        ensure!(
            !paths.contains_key(&path),
            RepeatedSnafu { path: &path }
        );
        paths.insert(path, kind);
    }
    let root = paths.get(Path::new(ROOT));
    ensure!(root.is_some_and(EntryType::is_dir), RootSnafu);
    _parents(&paths)
}

fn _supported(kind: EntryType) -> bool {
    kind.is_dir()
        || kind.is_file()
        || kind.is_gnu_sparse()
        || kind.is_symlink()
        || kind.is_hard_link()
}

// a hard link may only point back at a regular file already unpacked
fn _target(
    paths: &BTreeMap<PathBuf, EntryType>,
    target: &Path,
) -> Result<(), Error> {
    _validate(target)?;
    let regular = paths
        .get(target)
        .is_some_and(|kind| kind.is_file() || kind.is_gnu_sparse());
    ensure!(regular, TargetSnafu { path: target });
    Ok(())
}

fn _validate(path: &Path) -> Result<(), Error> {
    let normal = path
        .components()
        .all(|component| matches!(component, Component::Normal(_)));
    ensure!(path.starts_with(ROOT) && normal, PathSnafu { path });
    Ok(())
}

fn _parents(
    paths: &BTreeMap<PathBuf, EntryType>,
) -> Result<(), Error> {
    for path in paths.keys() {
        let mut ancestors = path
            .ancestors()
            .skip(1)
            .filter(|part| !part.as_os_str().is_empty());
        let orphan = ancestors.any(|ancestor| {
            !paths.get(ancestor).is_some_and(EntryType::is_dir)
        });
        ensure!(!orphan, ParentSnafu { path });
    }
    Ok(())
}
