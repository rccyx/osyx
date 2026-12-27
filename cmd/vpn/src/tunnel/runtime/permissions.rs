use super::error::{
    DirectorySnafu, Error, InsecureSnafu, InspectSnafu, LockSnafu,
    OpenSnafu, ReadSnafu, RemoveSnafu, WriteSnafu,
};
use snafu::{ResultExt, ensure};
use std::{
    fs::{self, DirBuilder, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::Path,
};

const PRIVATE_DIRECTORY: u32 = 0o700;

const PRIVATE_FILE: u32 = 0o600;

pub(super) fn create_directory(path: &Path) -> Result<(), Error> {
    DirBuilder::new()
        .mode(PRIVATE_DIRECTORY)
        .create(path)
        .context(DirectorySnafu { path })
}

pub(super) fn secure_directory(path: &Path) -> Result<(), Error> {
    let metadata =
        fs::symlink_metadata(path).context(InspectSnafu { path })?;
    ensure!(
        metadata.is_dir()
            && metadata.uid() == 0
            && metadata.mode() & 0o777 == PRIVATE_DIRECTORY,
        InsecureSnafu { path }
    );
    Ok(())
}

pub(super) fn exists(path: &Path) -> Result<bool, Error> {
    path.try_exists().context(InspectSnafu { path })
}

pub(super) fn discard(path: &Path) -> Result<(), Error> {
    if exists(path)? {
        fs::remove_dir_all(path).context(RemoveSnafu { path })?;
    }
    Ok(())
}

pub(super) fn lock(path: &Path) -> Result<File, Error> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .mode(PRIVATE_FILE)
        .custom_flags(nix::libc::O_NOFOLLOW)
        .open(path)
        .context(OpenSnafu { path })?;
    _secure_file(&file, path)?;
    file.lock().context(LockSnafu { path })?;
    Ok(file)
}

pub(super) fn read_private(path: &Path) -> Result<String, Error> {
    // a profile name is at most 128 bytes
    const LIMIT: u64 = 129;
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(nix::libc::O_NOFOLLOW)
        .open(path)
        .context(OpenSnafu { path })?;
    _secure_file(&file, path)?;
    let mut contents = String::new();
    file.take(LIMIT)
        .read_to_string(&mut contents)
        .context(ReadSnafu { path })?;
    Ok(contents)
}

pub(super) fn write_private(
    path: &Path,
    contents: &[u8],
) -> Result<(), Error> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(PRIVATE_FILE)
        .custom_flags(nix::libc::O_NOFOLLOW)
        .open(path)
        .context(OpenSnafu { path })?;
    file.write_all(contents)
        .and_then(|()| file.sync_all())
        .context(WriteSnafu { path })
}

fn _secure_file(file: &File, path: &Path) -> Result<(), Error> {
    let metadata = file.metadata().context(InspectSnafu { path })?;
    ensure!(
        metadata.is_file()
            && metadata.uid() == 0
            && metadata.mode() & 0o777 == PRIVATE_FILE,
        InsecureSnafu { path }
    );
    Ok(())
}
