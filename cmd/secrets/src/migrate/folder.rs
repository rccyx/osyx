use super::tree::{self, File, MARKER};
use crate::{
    error::{FileSnafu, Result, UncommittedSnafu},
    git::Git,
};
use snafu::{ResultExt, ensure};
use std::{
    ffi::OsStr,
    fs::{self, Permissions},
    io::{self, ErrorKind, Write},
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

#[derive(Clone, Copy)]
pub struct Update<'a> {
    pub old: &'a str,
    pub new: &'a str,
}

struct Refresh<'a> {
    file: &'a File,
    before: Option<&'a File>,
}

struct Replacement<'a> {
    path: &'a Path,
    contents: &'a [u8],
    mode: u32,
}

const PRIVATE: u32 = 0o600;

const EXECUTABLE: u32 = 0o700;

// git status for a folder that's only missing its .gpg-id
const WITHOUT_MARKER: &[u8] = b" D .gpg-id";

pub fn unchanged(git: &Git, commit: &str) -> Result<()> {
    let scratch = git.scratch()?;
    scratch.git.bytes(&["read-tree", commit])?;
    let status = scratch.git.bytes(&[
        "status",
        "--porcelain=v1",
        "-z",
        "--no-renames",
        "--untracked-files=all",
    ])?;
    let changed = status
        .split(|byte| *byte == 0)
        .find(|line| !line.is_empty() && *line != WITHOUT_MARKER)
        .and_then(|line| line.get(3..));
    ensure!(
        changed.is_none(),
        UncommittedSnafu {
            path: changed.map_or_else(PathBuf::new, |path| {
                OsStr::from_bytes(path).into()
            })
        }
    );
    Ok(())
}

// vlt, tfa, vpn and secrets-sync all stop without it, and whatever more is added
pub fn take_marker(git: &Git) -> Result<()> {
    let path = git.root().join(MARKER);
    match fs::remove_file(&path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        removed => removed.and_then(|()| _sync(git.root())),
    }
    .context(FileSnafu {
        operation: "take away",
        path,
    })
}

pub fn put_marker(git: &Git, commit: &str) -> Result<()> {
    _replace(
        git,
        &Replacement {
            path: Path::new(MARKER),
            contents: &tree::marker(git, commit)?,
            mode: PRIVATE,
        },
    )
}

// .gpg-id comes last, so no one uses the folder before it's complete
pub fn update(git: &Git, update: Update<'_>) -> Result<()> {
    let old = tree::files(git, update.old)?;
    for file in tree::files(git, update.new)? {
        if file.path != Path::new(MARKER) {
            let before = old.iter().find(|old| old.path == file.path);
            _refresh(
                git,
                &Refresh {
                    file: &file,
                    before,
                },
            )?;
        }
    }
    git.bytes(&["read-tree", update.new])?;
    put_marker(git, update.new)
}

fn _refresh(git: &Git, refresh: &Refresh<'_>) -> Result<()> {
    let Refresh { file, before } = *refresh;
    let path = git.root().join(&file.path);
    let current: Vec<u8> = match fs::read(&path) {
        // oops, someone deleted it, that's theirs to decide
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(());
        }
        read => read.context(FileSnafu {
            operation: "read",
            path,
        })?,
    };
    let contents = git.bytes(&["cat-file", "blob", &file.blob])?;
    if current == contents {
        return Ok(());
    }
    let known = match before {
        Some(old) => {
            git.bytes(&["cat-file", "blob", &old.blob])? == current
        }
        None => false,
    };
    ensure!(known, UncommittedSnafu { path: &file.path });
    _replace(
        git,
        &Replacement {
            path: &file.path,
            contents: &contents,
            mode: if file.executable() {
                EXECUTABLE
            } else {
                PRIVATE
            },
        },
    )
}

fn _replace(git: &Git, replacement: &Replacement<'_>) -> Result<()> {
    let path = git.root().join(replacement.path);
    _write(
        &git.root().join(".git"),
        &Replacement {
            path: &path,
            ..*replacement
        },
    )
    .context(FileSnafu {
        operation: "write",
        path,
    })
}

fn _write(
    staging: &Path,
    replacement: &Replacement<'_>,
) -> io::Result<()> {
    let Replacement {
        path,
        contents,
        mode,
    } = *replacement;
    let mut file = NamedTempFile::new_in(staging)?;
    file.write_all(contents)?;
    file.as_file()
        .set_permissions(Permissions::from_mode(mode))?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|error| error.error)?;
    path.parent().map_or(Ok(()), _sync)
}

fn _sync(directory: &Path) -> io::Result<()> {
    fs::File::open(directory)?.sync_all()
}
