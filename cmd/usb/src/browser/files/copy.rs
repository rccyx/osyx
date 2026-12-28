use super::{
    _cancel, _fd_path, Choice, Control, Error, Fingerprint, Kind,
    Pick, Request, entries,
    error::{
        CreateDirectorySnafu, DirectoryChangedSnafu,
        DirectoryReplaceSnafu, FlushDirectorySnafu,
        InspectDirectorySnafu, InspectEntrySnafu, SourceChangedSnafu,
        UnresolvedSnafu,
    },
    originals::{self, Copied},
    single::{self, FileCopy},
    usb_directory,
};
use nix::sys::stat::{Mode, mkdirat};
use snafu::{ResultExt, ensure};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};

struct CopyDir<'a> {
    source: &'a File,
    target: &'a File,
    relative: PathBuf,
}

struct EntryCopy<'a, 'b> {
    pick: &'a Pick,
    control: &'a mut Control<'b>,
}

struct Tree<'a, 'b> {
    copied: &'a mut Vec<Copied>,
    control: &'a mut Control<'b>,
}

pub fn execute(
    request: &Request,
    mut control: Control<'_>,
) -> Result<usize, Error> {
    let mut count = 0_usize;
    for pick in &request.picks {
        _cancel(&control)?;
        if pick.choice == Choice::Skip {
            continue;
        }
        ensure!(
            pick.choice != Choice::Pending,
            UnresolvedSnafu { path: &pick.name }
        );
        let copied = _copy_entry(
            request,
            EntryCopy {
                pick,
                control: &mut control,
            },
        )?;
        if request.moving {
            _cancel(&control)?;
            originals::remove(&request.source, &copied)?;
        }
        count = count.saturating_add(1);
    }
    Ok(count)
}

fn _copy_entry(
    request: &Request,
    input: EntryCopy<'_, '_>,
) -> Result<Vec<Copied>, Error> {
    let path = Path::new(&input.pick.name);
    let metadata =
        fs::symlink_metadata(_fd_path(&request.source).join(path))
            .context(InspectEntrySnafu { path })?;
    ensure!(
        Fingerprint::_read(&metadata) == input.pick.fingerprint,
        SourceChangedSnafu { path }
    );
    let copied = if input.pick.directory {
        _copy_directory(request, input)?
    } else {
        _copy_single(request, input)?
    };
    request.target.sync_all().context(FlushDirectorySnafu)?;
    Ok(copied)
}

fn _copy_directory(
    request: &Request,
    input: EntryCopy<'_, '_>,
) -> Result<Vec<Copied>, Error> {
    let EntryCopy { pick, control } = input;
    let path = Path::new(&pick.name);
    ensure!(
        pick.choice == Choice::Create,
        DirectoryReplaceSnafu { path }
    );
    let source = usb_directory(&request.source, path)?;
    let meta = source.metadata().context(InspectDirectorySnafu)?;
    ensure!(
        Fingerprint::_read(&meta) == pick.fingerprint,
        SourceChangedSnafu { path }
    );
    let target = _mkdir(&request.target, path)?;
    let mut copied = Vec::new();
    _copy_tree(
        CopyDir {
            source: &source,
            target: &target,
            relative: path.to_path_buf(),
        },
        Tree {
            copied: &mut copied,
            control,
        },
    )?;
    target.sync_all().context(FlushDirectorySnafu)?;
    Ok(copied)
}

fn _copy_single(
    request: &Request,
    input: EntryCopy<'_, '_>,
) -> Result<Vec<Copied>, Error> {
    let EntryCopy { pick, control } = input;
    let fingerprint = single::copy(
        FileCopy {
            source: &request.source,
            target: &request.target,
            name: &pick.name,
            expected_source: Some(pick.fingerprint),
            replace: if pick.choice == Choice::Replace {
                pick.destination
            } else {
                None
            },
        },
        control,
    )?;
    Ok(vec![Copied {
        path: PathBuf::from(&pick.name),
        fingerprint,
        directory: false,
    }])
}

fn _copy_tree(
    dir: CopyDir<'_>,
    tree: Tree<'_, '_>,
) -> Result<(), Error> {
    let Tree { copied, control } = tree;
    let meta =
        dir.source.metadata().context(InspectDirectorySnafu)?;
    let fingerprint = Fingerprint::_read(&meta);
    for entry in entries(dir.source)? {
        _cancel(control)?;
        let relative = dir.relative.join(&entry.name);
        let name = Path::new(&entry.name);
        if entry.kind == Kind::Directory {
            let source = usb_directory(dir.source, name)?;
            let target = _mkdir(dir.target, name)?;
            _copy_tree(
                CopyDir {
                    source: &source,
                    target: &target,
                    relative,
                },
                Tree { copied, control },
            )?;
            target.sync_all().context(FlushDirectorySnafu)?;
            continue;
        }
        let fingerprint = single::copy(
            FileCopy {
                source: dir.source,
                target: dir.target,
                name: &entry.name,
                expected_source: None,
                replace: None,
            },
            control,
        )?;
        copied.push(Copied {
            path: relative,
            fingerprint,
            directory: false,
        });
    }
    let after =
        dir.source.metadata().context(InspectDirectorySnafu)?;
    ensure!(
        Fingerprint::_read(&after) == fingerprint,
        DirectoryChangedSnafu {
            path: &dir.relative
        }
    );
    copied.push(Copied {
        path: dir.relative,
        fingerprint,
        directory: true,
    });
    Ok(())
}

fn _mkdir(parent: &File, name: &Path) -> Result<File, Error> {
    mkdirat(parent, name, Mode::from_bits_truncate(0o755))
        .context(CreateDirectorySnafu { path: name })?;
    usb_directory(parent, name)
}
