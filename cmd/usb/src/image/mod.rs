mod error;
mod stream;

use crate::storage::{Block, Bus, ImageDevice, ImageRequest};
use error::{
    CapacitySnafu, CreatePartialSnafu, EmptyImageSnafu, ExistsSnafu,
    FlushBackupSnafu, FlushDeviceSnafu, ForgetSnafu,
    InspectImageSnafu, NoFilenameSnafu, OpenImageSnafu, PublishSnafu,
    RewindSnafu, SameDriveSnafu, SpaceSnafu, TooLargeSnafu,
};
use nix::{
    fcntl::{
        AT_FDCWD, PosixFadviseAdvice, RenameFlags, posix_fadvise,
        renameat2,
    },
    sys::statvfs::statvfs,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    fs::{File, OpenOptions},
    io::{Seek, SeekFrom},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};
use stream::Stream;

pub use error::Error;

#[derive(Clone, Copy, Debug)]
pub enum Phase {
    Writing,
    Reading,
    Verifying,
}

#[derive(Clone, Copy, Debug)]
pub struct Progress {
    pub phase: Phase,
    pub done: u64,
    pub total: u64,
    pub rate: u64,
}

pub struct Control<'a> {
    pub cancel: &'a AtomicBool,
    pub report: &'a mut (dyn FnMut(Progress) + Send),
}

pub struct Flash<'a> {
    pub image: &'a Path,
    pub device: &'a Block,
    pub verify: bool,
}

pub struct Backup<'a> {
    pub device: &'a Block,
    pub image: &'a Path,
}

pub async fn flash(
    request: Flash<'_>,
    mut control: Control<'_>,
) -> Result<(), Error> {
    let path = request.image;
    let mut source =
        File::open(path).context(OpenImageSnafu { path })?;
    let meta =
        source.metadata().context(InspectImageSnafu { path })?;
    ensure!(
        meta.is_file() && meta.len() > 0,
        EmptyImageSnafu { path }
    );
    let device = Bus::open()
        .await?
        .open_image(ImageRequest {
            target: request.device,
            write: true,
        })
        .await?;
    ensure!(meta.len() <= device.size, TooLargeSnafu { path });
    ensure!(meta.dev() != device.number, SameDriveSnafu { path });
    let size = meta.len();
    let mut target = device.file;
    stream::copy(
        &mut Stream {
            source: &mut source,
            target: &mut target,
            size,
            phase: Phase::Writing,
        },
        &mut control,
    )?;
    target.sync_all().context(FlushDeviceSnafu)?;
    if !request.verify {
        return Ok(());
    }
    // the kernel still has what was just written in memory, without this
    // the check would read that instead of the drive
    posix_fadvise(
        &target,
        0,
        0,
        PosixFadviseAdvice::POSIX_FADV_DONTNEED,
    )
    .context(ForgetSnafu)?;
    source.seek(SeekFrom::Start(0)).context(RewindSnafu)?;
    target.seek(SeekFrom::Start(0)).context(RewindSnafu)?;
    stream::verify(
        &mut Stream {
            source: &mut source,
            target: &mut target,
            size,
            phase: Phase::Verifying,
        },
        &mut control,
    )
}

pub async fn backup(
    request: Backup<'_>,
    mut control: Control<'_>,
) -> Result<(), Error> {
    let path = request.image;
    let ImageDevice { mut file, size, .. } = Bus::open()
        .await?
        .open_image(ImageRequest {
            target: request.device,
            write: false,
        })
        .await?;
    ensure!(!path.exists(), ExistsSnafu { path });
    _fits(path, size)?;
    let partial = _partial(path)?;
    let mut target = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&partial)
        .context(CreatePartialSnafu { path: &partial })?;
    let saved = stream::copy(
        &mut Stream {
            source: &mut file,
            target: &mut target,
            size,
            phase: Phase::Reading,
        },
        &mut control,
    )
    .and_then(|()| {
        target
            .sync_all()
            .context(FlushBackupSnafu { path: &partial })
    });
    drop(target);
    if saved.is_err() {
        // half a backup is useless and would block the next try. the
        // backup's own error is the one worth showing
        let _removed = std::fs::remove_file(&partial);
    }
    saved?;
    renameat2(
        AT_FDCWD,
        &partial,
        AT_FDCWD,
        path,
        RenameFlags::RENAME_NOREPLACE,
    )
    .context(PublishSnafu { path })
}

fn _fits(path: &Path, size: u64) -> Result<(), Error> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let space =
        statvfs(parent).context(CapacitySnafu { path: parent })?;
    let available = space
        .blocks_available()
        .saturating_mul(space.fragment_size());
    ensure!(available >= size, SpaceSnafu { path: parent });
    Ok(())
}

fn _partial(path: &Path) -> Result<PathBuf, Error> {
    let mut name = path
        .file_name()
        .context(NoFilenameSnafu { path })?
        .to_owned();
    name.push(".partial");
    Ok(path.with_file_name(name))
}
