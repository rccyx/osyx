use super::{
    _fd_path, Error, Fingerprint,
    error::{
        FlushDirectorySnafu, InspectEntrySnafu, MoveChangedSnafu,
        MoveIdentitySnafu, MoveSourceChangedSnafu, NoNameSnafu,
        NoParentSnafu, RemoveSnafu,
    },
    usb_directory,
};
use nix::unistd::{UnlinkatFlags, unlinkat};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    ffi::OsStr,
    fs::{self, File, Metadata},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

pub struct Copied {
    pub path: PathBuf,
    pub fingerprint: Fingerprint,
    pub directory: bool,
}

struct Located<'a> {
    parent: File,
    name: &'a OsStr,
    meta: Metadata,
}

pub fn remove(source: &File, copied: &[Copied]) -> Result<(), Error> {
    // validate the entire copied tree before deleting any original
    for entry in copied {
        let path = &entry.path;
        let current = _locate(source, path)?;
        ensure!(
            Fingerprint::_read(&current.meta) == entry.fingerprint,
            MoveChangedSnafu { path }
        );
    }
    for entry in copied {
        _unlink(source, entry)?;
    }
    Ok(())
}

fn _unlink(source: &File, entry: &Copied) -> Result<(), Error> {
    let path = &entry.path;
    let Located { parent, name, meta } = _locate(source, path)?;
    ensure!(
        meta.dev() == entry.fingerprint.dev
            && meta.ino() == entry.fingerprint.ino,
        MoveIdentitySnafu { path }
    );
    ensure!(
        entry.directory
            || Fingerprint::_read(&meta) == entry.fingerprint,
        MoveSourceChangedSnafu { path }
    );
    let flags = if entry.directory {
        UnlinkatFlags::RemoveDir
    } else {
        UnlinkatFlags::NoRemoveDir
    };
    unlinkat(&parent, Path::new(name), flags)
        .context(RemoveSnafu { path })?;
    parent.sync_all().context(FlushDirectorySnafu)
}

fn _locate<'a>(
    source: &File,
    path: &'a Path,
) -> Result<Located<'a>, Error> {
    let parent = usb_directory(
        source,
        path.parent().context(NoParentSnafu { path })?,
    )?;
    let name = path.file_name().context(NoNameSnafu { path })?;
    let meta = fs::symlink_metadata(_fd_path(&parent).join(name))
        .context(InspectEntrySnafu { path })?;
    Ok(Located { parent, name, meta })
}
