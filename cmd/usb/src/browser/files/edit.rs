use super::{
    _entry, _validate, Error, Fingerprint,
    error::{
        CreateDirectorySnafu, FlushDirectorySnafu, InspectEntrySnafu,
        RenameChangedSnafu, RenameSnafu,
    },
    writable,
};
use nix::{
    fcntl::{RenameFlags, renameat2},
    sys::stat::{Mode, mkdirat},
};
use snafu::{ResultExt, ensure};
use std::{
    ffi::{OsStr, OsString},
    fs::File,
    path::Path,
};

pub struct Rename {
    pub name: OsString,
    _identity: Fingerprint,
}

#[derive(Clone, Copy)]
pub struct RenameTo<'a> {
    pub source: &'a Rename,
    pub name: &'a OsStr,
}

pub fn create_folder(dir: &File, name: &OsStr) -> Result<(), Error> {
    writable(dir)?;
    _validate(name)?;
    mkdirat(dir, Path::new(name), Mode::from_bits_truncate(0o755))
        .context(CreateDirectorySnafu { path: name })?;
    dir.sync_all().context(FlushDirectorySnafu)
}

pub fn plan_rename(
    dir: &File,
    name: OsString,
) -> Result<Rename, Error> {
    writable(dir)?;
    let identity = _identity(dir, &name)?;
    Ok(Rename {
        name,
        _identity: identity,
    })
}

pub fn rename(
    dir: &File,
    request: RenameTo<'_>,
) -> Result<(), Error> {
    writable(dir)?;
    _validate(request.name)?;
    let old = &request.source.name;
    ensure!(
        _identity(dir, old)? == request.source._identity,
        RenameChangedSnafu { path: old }
    );
    if old == request.name {
        return Ok(());
    }
    renameat2(
        dir,
        Path::new(old),
        dir,
        Path::new(request.name),
        RenameFlags::RENAME_NOREPLACE,
    )
    .context(RenameSnafu {
        from: old,
        to: request.name,
    })?;
    dir.sync_all().context(FlushDirectorySnafu)
}

fn _identity(dir: &File, name: &OsStr) -> Result<Fingerprint, Error> {
    let meta = _entry(dir, name)?
        .metadata()
        .context(InspectEntrySnafu { path: name })?;
    Ok(Fingerprint::_read(&meta))
}

#[cfg(test)]
#[path = "../../../tests/unit/browser/naming.rs"]
mod tests;
