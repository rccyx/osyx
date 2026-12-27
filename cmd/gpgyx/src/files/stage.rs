use super::{
    Error,
    error::{
        ExistsSnafu, InspectSnafu, IrregularSnafu, OpenSnafu,
        PublishSnafu, RenameSnafu, SyncSnafu,
    },
};
use nix::fcntl::{AT_FDCWD, RenameFlags, renameat2};
use snafu::{ResultExt, ensure};
use std::{
    fs::{self, File},
    io,
    os::unix::fs::OpenOptionsExt,
    path::Path,
};
use tempfile::NamedTempFile;

pub fn available(path: &Path) -> Result<(), Error> {
    match path.symlink_metadata() {
        Ok(_) => ExistsSnafu { path }.fail(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Ok(())
        }
        Err(source) => Err(source).context(InspectSnafu { path }),
    }
}

// persist_noclobber refuses to replace anything that appeared meanwhile
pub fn publish(
    stage: NamedTempFile,
    path: &Path,
) -> Result<(), Error> {
    stage
        .as_file()
        .sync_all()
        .context(SyncSnafu { path: stage.path() })?;
    stage
        .persist_noclobber(path)
        .map_err(|error| error.error)
        .context(PublishSnafu { path })?;
    sync(parent(path))
}

pub fn rename(from: &Path, to: &Path) -> Result<(), Error> {
    renameat2(
        AT_FDCWD,
        from,
        AT_FDCWD,
        to,
        RenameFlags::RENAME_NOREPLACE,
    )
    .context(RenameSnafu { from, to })
}

pub fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

pub fn sync(path: &Path) -> Result<(), Error> {
    File::open(path)
        .and_then(|file| file.sync_all())
        .context(SyncSnafu { path })
}

// O_NONBLOCK keeps a fifo from hanging the open before the type check
pub fn open(path: &Path) -> Result<File, Error> {
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK)
        .open(path)
        .context(OpenSnafu { path })?;
    let metadata = file.metadata().context(InspectSnafu { path })?;
    ensure!(metadata.is_file(), IrregularSnafu { path });
    Ok(file)
}
