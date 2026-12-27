use ignore::{DirEntry, Walk, WalkBuilder};
use std::{
    fs::{self, FileType},
    io,
    path::{Path, PathBuf},
};

pub use ignore::Error;

#[derive(Clone)]
pub struct Entry {
    pub path: PathBuf,
    pub kind: FileType,
}

pub fn list(root: &Path) -> io::Result<Vec<Entry>> {
    fs::read_dir(root)?
        .map(|entry| {
            let entry = entry?;
            Ok(Entry {
                path: entry.path(),
                kind: entry.file_type()?,
            })
        })
        .collect()
}

pub fn directory(path: &Path) -> io::Result<PathBuf> {
    let path = path.canonicalize()?;
    if !path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            path.display().to_string(),
        ));
    }
    Ok(path)
}

#[must_use]
pub fn walk(root: &Path) -> Walk {
    _unfiltered(root).build()
}

pub fn walk_pruned(
    root: &Path,
    include: impl Fn(&DirEntry) -> bool + Send + Sync + 'static,
) -> Walk {
    _unfiltered(root).filter_entry(include).build()
}

pub fn visible(
    root: &Path,
    depth: Option<usize>,
) -> impl Iterator<Item = Result<Entry, Error>> {
    _unfiltered(root)
        .parents(true)
        .git_ignore(true)
        .require_git(false)
        .max_depth(depth)
        .filter_entry(|entry| {
            entry.depth() == 0 || entry.file_name() != ".git"
        })
        .build()
        .filter_map(|entry| match entry {
            Ok(entry) if entry.depth() == 0 => None,
            Ok(entry) => Some(_entry(entry)),
            Err(error) => Some(Err(error)),
        })
}

fn _unfiltered(root: &Path) -> WalkBuilder {
    let mut walk = WalkBuilder::new(root);
    walk.standard_filters(false).follow_links(false);
    walk
}

fn _entry(entry: DirEntry) -> Result<Entry, Error> {
    let kind = entry.file_type().map_or_else(
        || {
            entry
                .path()
                .symlink_metadata()
                .map(|metadata| metadata.file_type())
                .map_err(Error::Io)
        },
        Ok,
    )?;
    Ok(Entry {
        path: entry.into_path(),
        kind,
    })
}
