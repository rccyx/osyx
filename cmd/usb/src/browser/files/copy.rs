use super::{
    _cancel, _fd_path, _file, Choice, Control, Error, Fingerprint,
    Kind, Pick, Progress, Request, entries,
    error::{
        ChangedDuringSnafu, ChunkSnafu, CreateDirectorySnafu,
        CreateTemporarySnafu, DestinationChangedSnafu,
        DirectoryChangedSnafu, DirectoryReplaceSnafu,
        FlushDirectorySnafu, FlushFileSnafu, InspectDestinationSnafu,
        InspectDirectorySnafu, InspectEntrySnafu, LengthSnafu,
        PublishSnafu, ReadFileSnafu, SourceChangedSnafu,
        UnresolvedSnafu, WriteFileSnafu,
    },
    originals::{self, Copied},
    usb_directory,
};
use nix::{
    fcntl::{OFlag, RenameFlags, openat, renameat2},
    sys::stat::{Mode, mkdirat},
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    ffi::OsStr,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};

struct CopyDir<'a> {
    source: &'a File,
    target: &'a File,
    relative: PathBuf,
}

#[derive(Clone, Copy)]
struct FileCopy<'a> {
    source: &'a File,
    target: &'a File,
    name: &'a OsStr,
    replace: Option<Fingerprint>,
    expected_source: Option<Fingerprint>,
}

struct EntryCopy<'a, 'b> {
    pick: &'a Pick,
    control: &'a mut Control<'b>,
}

struct Tree<'a, 'b> {
    copied: &'a mut Vec<Copied>,
    control: &'a mut Control<'b>,
}

struct Transfer<'a> {
    source: &'a mut File,
    target: &'a mut File,
    name: &'a OsStr,
    total: u64,
}

const BUFFER: usize = 1024 * 1024;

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
    let fingerprint = _copy_file(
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
        let fingerprint = _copy_file(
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

fn _copy_file(
    input: FileCopy<'_>,
    control: &mut Control<'_>,
) -> Result<Fingerprint, Error> {
    let path = Path::new(input.name);
    let mut source = _file(input.source, input.name)?;
    let meta =
        source.metadata().context(InspectEntrySnafu { path })?;
    let fingerprint = Fingerprint::_read(&meta);
    ensure!(
        input
            .expected_source
            .is_none_or(|expected| expected == fingerprint),
        SourceChangedSnafu { path }
    );
    // the source inode keeps temporary names apart, and copies run one at a time
    let temp = format!(
        ".usb-{}-{}.partial",
        std::process::id(),
        fingerprint.ino
    );
    let fd = openat(
        input.target,
        Path::new(&temp),
        OFlag::O_WRONLY
            | OFlag::O_CREAT
            | OFlag::O_EXCL
            | OFlag::O_CLOEXEC,
        Mode::from_bits_truncate(0o600),
    )
    .context(CreateTemporarySnafu { path })?;
    let mut target = File::from(fd);
    let done = _transfer(
        &mut Transfer {
            source: &mut source,
            target: &mut target,
            name: input.name,
            total: fingerprint.size,
        },
        control,
    )?;
    let after =
        source.metadata().context(InspectEntrySnafu { path })?;
    ensure!(
        done == fingerprint.size
            && Fingerprint::_read(&after) == fingerprint,
        ChangedDuringSnafu { path }
    );
    target.sync_all().context(FlushFileSnafu { path })?;
    drop(target);
    renameat2(
        input.target,
        Path::new(&temp),
        input.target,
        path,
        _publish_flags(&input)?,
    )
    .context(PublishSnafu { path })?;
    Ok(fingerprint)
}

fn _transfer(
    transfer: &mut Transfer<'_>,
    control: &mut Control<'_>,
) -> Result<u64, Error> {
    let path = Path::new(transfer.name);
    let mut done = 0_u64;
    let mut buffer = vec![0; BUFFER];
    loop {
        _cancel(control)?;
        let size = transfer
            .source
            .read(&mut buffer)
            .context(ReadFileSnafu { path })?;
        if size == 0 {
            return Ok(done);
        }
        let chunk =
            buffer.get(..size).context(ChunkSnafu { count: size })?;
        transfer
            .target
            .write_all(chunk)
            .context(WriteFileSnafu { path })?;
        done = done.saturating_add(
            u64::try_from(size).context(LengthSnafu)?,
        );
        (control.report)(Progress {
            name: transfer.name.to_string_lossy().into_owned(),
            done,
            total: transfer.total,
        });
    }
}

fn _publish_flags(
    input: &FileCopy<'_>,
) -> Result<RenameFlags, Error> {
    let Some(expected) = input.replace else {
        return Ok(RenameFlags::RENAME_NOREPLACE);
    };
    let path = Path::new(input.name);
    let current =
        fs::symlink_metadata(_fd_path(input.target).join(input.name))
            .context(InspectDestinationSnafu { path })?;
    ensure!(
        current.is_file() && Fingerprint::_read(&current) == expected,
        DestinationChangedSnafu { path }
    );
    Ok(RenameFlags::empty())
}

fn _mkdir(parent: &File, name: &Path) -> Result<File, Error> {
    mkdirat(parent, name, Mode::from_bits_truncate(0o755))
        .context(CreateDirectorySnafu { path: name })?;
    usb_directory(parent, name)
}
