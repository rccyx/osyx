mod copy;
mod delete;
mod edit;
mod error;
mod originals;
mod single;

use error::{
    CanceledSnafu, InspectDestinationSnafu, InspectDirectorySnafu,
    InspectEntrySnafu, InvalidNameSnafu, ListDirectorySnafu,
    NotFileSnafu, NothingSelectedSnafu, OpenDirectorySnafu,
    OpenEntrySnafu, OpenFileSnafu, OverlapSnafu, ReadOnlySnafu,
    ResolveDirectorySnafu, SameDirectorySnafu, StatvfsSnafu,
    UnsupportedSnafu,
};
use nix::{
    fcntl::{OFlag, OpenHow, ResolveFlag, openat2},
    sys::statvfs::{FsFlags, fstatvfs},
};
use snafu::{IntoError, ResultExt, ensure};
use std::{
    ffi::{OsStr, OsString},
    fs::{self, DirEntry, File, Metadata},
    io,
    os::{fd::AsRawFd, unix::fs::MetadataExt},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

pub use copy::execute;
pub use delete::{
    DeletePlan, DeleteRequest, Selected, delete, plan_delete,
};
pub use edit::{
    Rename, RenameTo, create_folder, plan_rename, rename,
};
pub use error::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Create,
    Pending,
    Skip,
    Replace,
}

#[derive(Clone, Debug)]
pub struct Pick {
    pub name: OsString,
    pub directory: bool,
    pub choice: Choice,
    pub replaceable: bool,
    fingerprint: Fingerprint,
    destination: Option<Fingerprint>,
}

pub struct Review<'a> {
    pub source: &'a File,
    pub target: &'a File,
    pub names: Vec<OsString>,
}

pub struct Request {
    pub source: File,
    pub target: File,
    pub picks: Vec<Pick>,
    pub moving: bool,
}

pub struct Control<'a> {
    pub cancel: &'a AtomicBool,
    pub report: &'a mut dyn FnMut(Progress),
}

pub struct Progress {
    pub name: String,
    pub done: u64,
    pub total: u64,
}

pub struct Entry {
    pub name: OsString,
    pub kind: Kind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Directory,
    File,
    Executable,
    Link,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fingerprint {
    dev: u64,
    ino: u64,
    size: u64,
    modified: i64,
    nanos: i64,
}

#[derive(Clone, Copy)]
struct Directory<'a> {
    parent: &'a File,
    relative: &'a Path,
}

struct Directories<'a> {
    source: &'a File,
    target: &'a File,
    source_root: PathBuf,
    target_root: PathBuf,
}

pub fn directory(
    parent: &File,
    relative: &Path,
) -> Result<File, Error> {
    _directory(Directory { parent, relative }, false)
}

pub fn usb_directory(
    parent: &File,
    relative: &Path,
) -> Result<File, Error> {
    _directory(Directory { parent, relative }, true)
}

pub fn entries(dir: &File) -> Result<Vec<Entry>, Error> {
    fs::read_dir(_fd_path(dir))
        .and_then(|listing| {
            listing
                .map(|entry| {
                    let entry = entry?;
                    Ok(Entry {
                        kind: _kind(&entry)?,
                        name: entry.file_name(),
                    })
                })
                .collect()
        })
        .context(ListDirectorySnafu)
}

pub fn review(review: Review<'_>) -> Result<Vec<Pick>, Error> {
    let Review {
        source,
        target,
        names,
    } = review;
    ensure!(!names.is_empty(), NothingSelectedSnafu);
    let a = source.metadata().context(InspectDirectorySnafu)?;
    let b = target.metadata().context(InspectDirectorySnafu)?;
    ensure!(
        a.dev() != b.dev() || a.ino() != b.ino(),
        SameDirectorySnafu
    );
    let dirs = Directories {
        source,
        target,
        source_root: fs::read_link(_fd_path(source))
            .context(ResolveDirectorySnafu)?,
        target_root: fs::read_link(_fd_path(target))
            .context(ResolveDirectorySnafu)?,
    };
    names.into_iter().map(|name| _pick(&dirs, name)).collect()
}

pub fn writable(dir: &File) -> Result<(), Error> {
    ensure!(!readonly(dir)?, ReadOnlySnafu);
    Ok(())
}

pub fn readonly(dir: &File) -> Result<bool, Error> {
    Ok(fstatvfs(dir)
        .context(StatvfsSnafu)?
        .flags()
        .contains(FsFlags::ST_RDONLY))
}

impl Fingerprint {
    fn _read(metadata: &Metadata) -> Self {
        Self {
            dev: metadata.dev(),
            ino: metadata.ino(),
            size: metadata.len(),
            modified: metadata.mtime(),
            nanos: metadata.mtime_nsec(),
        }
    }
}

fn _kind(entry: &DirEntry) -> io::Result<Kind> {
    let file_type = entry.file_type()?;
    if file_type.is_dir() {
        return Ok(Kind::Directory);
    }
    if file_type.is_symlink() {
        return Ok(Kind::Link);
    }
    if !file_type.is_file() {
        return Ok(Kind::Other);
    }
    if entry.metadata()?.mode() & 0o111 != 0 {
        return Ok(Kind::Executable);
    }
    Ok(Kind::File)
}

fn _pick(
    dirs: &Directories<'_>,
    name: OsString,
) -> Result<Pick, Error> {
    _validate(&name)?;
    let source = dirs.source_root.join(&name);
    let target = dirs.target_root.join(&name);
    ensure!(
        !source.starts_with(&target) && !target.starts_with(&source),
        OverlapSnafu { path: &source }
    );
    let metadata =
        fs::symlink_metadata(_fd_path(dirs.source).join(&name))
            .context(InspectEntrySnafu { path: &source })?;
    ensure!(
        metadata.is_file() || metadata.is_dir(),
        UnsupportedSnafu { path: &source }
    );
    let existing =
        _existing(&_fd_path(dirs.target).join(&name), &target)?;
    Ok(Pick {
        directory: metadata.is_dir(),
        choice: if existing.is_some() {
            Choice::Pending
        } else {
            Choice::Create
        },
        replaceable: metadata.is_file()
            && existing.as_ref().is_some_and(Metadata::is_file),
        fingerprint: Fingerprint::_read(&metadata),
        destination: existing.as_ref().map(Fingerprint::_read),
        name,
    })
}

fn _existing(
    path: &Path,
    shown: &Path,
) -> Result<Option<Metadata>, Error> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(Some(meta)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Ok(None)
        }
        Err(error) => {
            Err(InspectDestinationSnafu { path: shown }
                .into_error(error))
        }
    }
}

fn _validate(name: &OsStr) -> Result<(), Error> {
    let path = Path::new(name);
    ensure!(
        path.components().count() == 1
            && path.file_name() == Some(name)
            && !name.as_encoded_bytes().contains(&0),
        InvalidNameSnafu { path }
    );
    Ok(())
}

fn _entry(parent: &File, name: &OsStr) -> Result<File, Error> {
    _validate(name)?;
    let how = OpenHow::new()
        .flags(OFlag::O_PATH | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC)
        .resolve(
            ResolveFlag::RESOLVE_BENEATH
                | ResolveFlag::RESOLVE_NO_SYMLINKS
                | ResolveFlag::RESOLVE_NO_XDEV,
        );
    let fd = openat2(parent, Path::new(name), how)
        .context(OpenEntrySnafu { path: name })?;
    Ok(File::from(fd))
}

fn _fd_path(dir: &File) -> PathBuf {
    PathBuf::from(format!("/proc/self/fd/{}", dir.as_raw_fd()))
}

fn _directory(dir: Directory<'_>, usb: bool) -> Result<File, Error> {
    let Directory { parent, relative } = dir;
    let path = if relative.as_os_str().is_empty() {
        Path::new(".")
    } else {
        relative
    };
    let mut resolve = ResolveFlag::RESOLVE_BENEATH
        | ResolveFlag::RESOLVE_NO_SYMLINKS;
    if usb {
        resolve |= ResolveFlag::RESOLVE_NO_XDEV;
    }
    let how = OpenHow::new()
        .flags(
            OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_CLOEXEC,
        )
        .resolve(resolve);
    let fd = openat2(parent, path, how)
        .context(OpenDirectorySnafu { path })?;
    Ok(File::from(fd))
}

fn _file(parent: &File, name: &OsStr) -> Result<File, Error> {
    let how = OpenHow::new()
        .flags(OFlag::O_RDONLY | OFlag::O_CLOEXEC | OFlag::O_NONBLOCK)
        .resolve(
            ResolveFlag::RESOLVE_BENEATH
                | ResolveFlag::RESOLVE_NO_SYMLINKS
                | ResolveFlag::RESOLVE_NO_XDEV,
        );
    let fd = openat2(parent, Path::new(name), how)
        .context(OpenFileSnafu { path: name })?;
    let file = File::from(fd);
    let meta =
        file.metadata().context(InspectEntrySnafu { path: name })?;
    ensure!(meta.is_file(), NotFileSnafu { path: name });
    Ok(file)
}

fn _cancel(control: &Control<'_>) -> Result<(), Error> {
    ensure!(!control.cancel.load(Ordering::Relaxed), CanceledSnafu);
    Ok(())
}

#[cfg(test)]
#[path = "../../../tests/unit/browser/transfer.rs"]
mod tests;
