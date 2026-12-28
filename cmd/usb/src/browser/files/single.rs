use super::{
    _cancel, _fd_path, _file, Control, Error, Fingerprint, Progress,
    error::{
        ChangedDuringSnafu, ChunkSnafu, CreateTemporarySnafu,
        DestinationChangedSnafu, FlushFileSnafu,
        InspectDestinationSnafu, InspectEntrySnafu, LengthSnafu,
        PublishSnafu, ReadFileSnafu, SourceChangedSnafu,
        WriteFileSnafu,
    },
};
use nix::{
    fcntl::{OFlag, RenameFlags, openat, renameat2},
    sys::stat::Mode,
    unistd::{UnlinkatFlags, unlinkat},
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    ffi::OsStr,
    fs::{self, File},
    io::{Read, Write},
    os::unix::fs::MetadataExt,
    path::Path,
};

#[derive(Clone, Copy)]
pub struct FileCopy<'a> {
    pub source: &'a File,
    pub target: &'a File,
    pub name: &'a OsStr,
    pub replace: Option<Fingerprint>,
    pub expected_source: Option<Fingerprint>,
}

struct Partial<'a> {
    input: FileCopy<'a>,
    source: File,
    target: File,
    name: &'a Path,
    fingerprint: Fingerprint,
}

struct Transfer<'a> {
    source: &'a mut File,
    target: &'a mut File,
    name: &'a OsStr,
    total: u64,
}

const BUFFER: usize = 1024 * 1024;

// a file only gets its real name once all of it is there
pub fn copy(
    input: FileCopy<'_>,
    control: &mut Control<'_>,
) -> Result<Fingerprint, Error> {
    let path = Path::new(input.name);
    let source = _file(input.source, input.name)?;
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
    let temp = Path::new(&temp);
    // the source's own mode, so a copied script still runs
    let fd = openat(
        input.target,
        temp,
        OFlag::O_WRONLY
            | OFlag::O_CREAT
            | OFlag::O_EXCL
            | OFlag::O_CLOEXEC,
        Mode::from_bits_truncate(meta.mode() & 0o777),
    )
    .context(CreateTemporarySnafu { path })?;
    let copied = _fill(
        Partial {
            input,
            source,
            target: File::from(fd),
            name: temp,
            fingerprint,
        },
        control,
    );
    if copied.is_err() {
        // the copy's own error is the one worth showing
        let _removed =
            unlinkat(input.target, temp, UnlinkatFlags::NoRemoveDir);
    }
    copied.map(|()| fingerprint)
}

fn _fill(
    partial: Partial<'_>,
    control: &mut Control<'_>,
) -> Result<(), Error> {
    let Partial {
        input,
        mut source,
        mut target,
        name,
        fingerprint,
    } = partial;
    let path = Path::new(input.name);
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
        name,
        input.target,
        path,
        _publish_flags(&input)?,
    )
    .context(PublishSnafu { path })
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
