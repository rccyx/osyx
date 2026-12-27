use super::{_stem, Directory, Entry, Vlt};
use crate::error::{FileSnafu, Result};
use snafu::ResultExt;
use std::{fs, path::Path};

impl Vlt {
    pub fn list(&self, path: &Path) -> Result<Vec<Entry>> {
        _list(&self._directory(path)?, Listing::Vlt(path))
    }

    pub fn search(&self, search: Search<'_>) -> Result<Vec<Entry>> {
        let query = search.query.to_lowercase();
        let mut pending = vec![search.path.to_path_buf()];
        let mut matches = Vec::new();
        while let Some(directory) = pending.pop() {
            let entries = self.list(&directory)?;
            pending.extend(
                entries
                    .iter()
                    .filter(|entry| entry.directory)
                    .map(|entry| entry.path.clone()),
            );
            matches.extend(
                entries
                    .into_iter()
                    .filter(|entry| _matches(entry, &query)),
            );
        }
        matches.sort_unstable_by(|left, right| {
            left.path.cmp(&right.path)
        });
        Ok(matches)
    }
}

#[derive(Clone, Copy)]
pub struct Search<'a> {
    pub path: &'a Path,
    pub query: &'a str,
}

#[derive(Clone, Copy)]
enum Listing<'a> {
    Vlt(&'a Path),
    Local(&'a Path),
}

pub fn local_list(path: &Path) -> Result<Vec<Entry>> {
    _list(&Directory::absolute(path)?, Listing::Local(path))
}

fn _list(
    dir: &Directory,
    listing: Listing<'_>,
) -> Result<Vec<Entry>> {
    let context = |_: &mut std::io::Error| FileSnafu {
        operation: "list directory",
        path: &dir.path,
    };
    let mut entries = Vec::new();
    for item in fs::read_dir(dir.anchor()).with_context(context)? {
        let item = item.with_context(context)?;
        if let Some(entry) =
            _entry(&item, &listing).with_context(context)?
        {
            entries.push(entry);
        }
    }
    entries.sort_unstable_by(|left, right| {
        right
            .directory
            .cmp(&left.directory)
            .then_with(|| left.name.cmp(&right.name))
    });
    Ok(entries)
}

fn _entry(
    item: &fs::DirEntry,
    listing: &Listing<'_>,
) -> std::io::Result<Option<Entry>> {
    let kind = item.file_type()?;
    let name = item.file_name();
    let (path, name) = match (listing, kind.is_file(), kind.is_dir())
    {
        (Listing::Vlt(base), true, _) => {
            let Some(stem) = _stem(&name) else {
                return Ok(None);
            };
            (base.join(&name), stem.to_owned())
        }
        (Listing::Local(base), true, _)
        | (Listing::Vlt(base) | Listing::Local(base), _, true) => {
            (base.join(&name), name)
        }
        _ => return Ok(None),
    };
    Ok(Some(Entry {
        path,
        name,
        directory: kind.is_dir(),
    }))
}

fn _matches(entry: &Entry, query: &str) -> bool {
    entry.name.to_string_lossy().to_lowercase().contains(query)
}
