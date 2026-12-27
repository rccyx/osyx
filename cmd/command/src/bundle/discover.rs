use super::error::{
    CwdSnafu, Error, KindSnafu, OrphanSnafu, ResolveSnafu, WalkSnafu,
};
use ignore::WalkBuilder;
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    collections::BTreeSet,
    ffi::OsStr,
    fs,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub(super) struct Selection {
    pub root: PathBuf,
    pub files: BTreeSet<PathBuf>,
}

pub(super) fn select(inputs: &[PathBuf]) -> Result<Selection, Error> {
    let cwd = std::env::current_dir()
        .and_then(|cwd| cwd.canonicalize())
        .context(CwdSnafu)?;
    let repository = _git_root(&cwd);
    let origin = repository.as_deref().unwrap_or(&cwd);
    let default = [origin.to_path_buf()];
    let inputs = if inputs.is_empty() { &default } else { inputs };
    let mut roots = Vec::new();
    let mut files = BTreeSet::new();
    for input in inputs {
        let path = input
            .canonicalize()
            .context(ResolveSnafu { path: input })?;
        let metadata = fs::metadata(&path)
            .context(ResolveSnafu { path: &path })?;
        if metadata.is_file() {
            let parent =
                path.parent().context(OrphanSnafu { path: &path })?;
            roots.push(parent.to_path_buf());
            files.insert(path);
            continue;
        }
        ensure!(metadata.is_dir(), KindSnafu { path });
        _directory(&path, &mut files)?;
        roots.push(path);
    }
    let root = _bundle_root(&roots, origin);
    Ok(Selection { root, files })
}

fn _bundle_root(roots: &[PathBuf], origin: &Path) -> PathBuf {
    let common = crate::path::common(roots);
    if common == origin {
        return common;
    }
    if let Some(root) = _git_root(&common) {
        return root;
    }
    if common.starts_with(origin) {
        return origin.to_path_buf();
    }
    common
}

fn _git_root(directory: &Path) -> Option<PathBuf> {
    let git = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(directory)
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    let root =
        Path::new(OsStr::from_bytes(git.stdout.strip_suffix(b"\n")?));
    directory.starts_with(root).then(|| root.to_path_buf())
}

fn _directory(
    root: &Path,
    files: &mut BTreeSet<PathBuf>,
) -> Result<(), Error> {
    for entry in WalkBuilder::new(root)
        .hidden(false)
        .require_git(false)
        .follow_links(false)
        .filter_entry(|entry| {
            entry.depth() == 0 || entry.file_name() != ".git"
        })
        .build()
    {
        let entry = entry.context(WalkSnafu { path: root })?;
        if entry.file_type().is_some_and(|kind| kind.is_file()) {
            files.insert(entry.into_path());
        }
    }
    Ok(())
}
