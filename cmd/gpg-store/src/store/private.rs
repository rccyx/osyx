use super::error::{
    Error, InsecureDirectorySnafu, InsecureFileSnafu, InspectSnafu,
    NotInitializedSnafu, OpenSnafu, SyncSnafu,
};
use nix::unistd::geteuid;
use snafu::{ResultExt, ensure};
use std::{
    fs::{self, File, OpenOptions},
    io::ErrorKind,
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::Path,
};

pub(super) const PRIVATE_DIRECTORY: u32 = 0o700;

pub(super) fn directory(dir: &Path) -> Result<(), Error> {
    let metadata = match fs::symlink_metadata(dir) {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return NotInitializedSnafu { dir }.fail();
        }
        inspected => inspected.context(InspectSnafu { path: dir })?,
    };
    ensure!(
        metadata.is_dir()
            && metadata.uid() == geteuid().as_raw()
            && metadata.mode() & 0o777 == PRIVATE_DIRECTORY,
        InsecureDirectorySnafu { dir }
    );
    Ok(())
}

pub(super) fn file(path: &Path) -> Result<File, Error> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK)
        .open(path)
        .context(OpenSnafu { path })?;
    let metadata = file.metadata().context(InspectSnafu { path })?;
    ensure!(
        metadata.is_file() && metadata.uid() == geteuid().as_raw(),
        InsecureFileSnafu { path }
    );
    Ok(file)
}

pub(super) fn exists(path: &Path) -> Result<bool, Error> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            Ok(false)
        }
        Err(source) => Err(Error::Inspect {
            path: path.into(),
            source,
        }),
    }
}

pub(super) fn sync(dir: &Path) -> Result<(), Error> {
    File::open(dir)
        .and_then(|directory| directory.sync_all())
        .context(SyncSnafu { dir })
}
