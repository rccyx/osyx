use crate::{
    error::{
        ForeignSnafu, InvalidKeySnafu, KeyEncodingSnafu, NoKeySnafu,
        Result,
    },
    git::Git,
};
use snafu::{OptionExt, ResultExt};
use std::{
    ffi::OsStr,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

pub struct File {
    pub mode: String,
    pub blob: String,
    pub path: PathBuf,
}

pub const MARKER: &str = ".gpg-id";

const EXECUTABLE: &str = "100755";

const SUFFIX: &[u8] = b".gpg";

impl File {
    pub fn executable(&self) -> bool {
        self.mode == EXECUTABLE
    }

    pub fn marker(&self) -> bool {
        self.path.file_name() == Some(OsStr::new(MARKER))
    }
}

pub fn files(git: &Git, commit: &str) -> Result<Vec<File>> {
    let listing =
        git.bytes(&["ls-tree", "-rz", "--full-tree", commit])?;
    listing
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
        .map(|entry| {
            _parse(entry).with_context(|| ForeignSnafu {
                commit,
                path: _path(entry),
            })
        })
        .collect()
}

// what the root .gpg-id of a commit says
pub fn key(git: &Git, commit: &str) -> Result<String> {
    let text = marker(git, commit)?;
    let text = std::str::from_utf8(&text)
        .context(KeyEncodingSnafu { commit })?;
    gpg_store::fingerprint(text.trim())
        .context(InvalidKeySnafu { commit })
}

pub fn marker(git: &Git, commit: &str) -> Result<Vec<u8>> {
    let files = files(git, commit)?;
    let marker = files
        .iter()
        .find(|file| file.path == Path::new(MARKER))
        .context(NoKeySnafu { commit })?;
    Ok(git.bytes(&["cat-file", "blob", &marker.blob])?)
}

// "<mode> <type> <object>\t<path>"
fn _parse(entry: &[u8]) -> Option<File> {
    let tab = entry.iter().position(|byte| *byte == b'\t')?;
    let about = std::str::from_utf8(entry.get(..tab)?).ok()?;
    let mut fields = about.split(' ');
    let mode = fields.next()?;
    let kind = fields.next()?;
    let blob = fields.next()?;
    let file = File {
        mode: mode.into(),
        blob: blob.into(),
        path: _path(entry),
    };
    let encrypted = file.marker()
        || file.path.as_os_str().as_bytes().ends_with(SUFFIX);
    (kind == "blob"
        && matches!(mode, "100644" | EXECUTABLE)
        && encrypted)
        .then_some(file)
}

fn _path(entry: &[u8]) -> PathBuf {
    let path = entry
        .splitn(2, |byte| *byte == b'\t')
        .nth(1)
        .unwrap_or(entry);
    PathBuf::from(OsStr::from_bytes(path))
}
