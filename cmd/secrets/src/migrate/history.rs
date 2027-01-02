use super::tree::{self, File};
use crate::{
    error::{
        CommitSnafu, DifferentSnafu, LockedSnafu, MismatchSnafu,
        MissingParentSnafu, Result, SealingSnafu, UncopiedSnafu,
    },
    git::{Feed, Git},
    signals::Signals,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{collections::HashMap, os::unix::ffi::OsStrExt};

#[derive(Clone, Copy)]
pub struct Source<'a> {
    pub git: &'a Git,
    pub signals: &'a Signals,
    pub key: &'a str,
}

// old object names to new ones
struct History<'a> {
    source: Source<'a>,
    marker: String,
    blobs: HashMap<String, String>,
    commits: HashMap<String, String>,
}

struct Version<'a> {
    commit: &'a str,
    file: &'a File,
}

const COMMIT_HEADERS: [&[u8]; 3] =
    [b"author ", b"committer ", b"encoding "];

const STORE: [&str; 3] = ["hash-object", "-w", "--stdin"];

const PARENT: &[u8] = b"parent ";

// the same commits for another key, as loose objects nothing points to yet
pub fn rewrite(source: Source<'_>, head: &str) -> Result<String> {
    let marker = source.git.feed(&Feed {
        args: &STORE,
        bytes: format!("{}\n", source.key).as_bytes(),
    })?;
    let mut history = History {
        source,
        marker,
        blobs: HashMap::new(),
        commits: HashMap::new(),
    };
    let commits = source.git.text(&[
        "rev-list",
        "--reverse",
        "--topo-order",
        head,
    ])?;
    for commit in commits.lines() {
        history._copy(commit)?;
    }
    let new = _copied(&history.commits, head)?.to_owned();
    for commit in commits.lines() {
        history._compare(commit)?;
    }
    let count = source.git.text(&["rev-list", "--count", &new])?;
    ensure!(
        count == commits.lines().count().to_string(),
        MismatchSnafu { commit: head }
    );
    Ok(new)
}

impl History<'_> {
    fn _copy(&mut self, commit: &str) -> Result<()> {
        let files = tree::files(self.source.git, commit)?;
        for file in files.iter().filter(|file| !file.marker()) {
            self._encrypt(&Version { commit, file })?;
        }
        let git = self.source.git;
        let raw = git.bytes(&["cat-file", "commit", commit])?;
        // the headers end at the first empty line
        let end = raw
            .windows(2)
            .position(|pair| pair == b"\n\n")
            .context(CommitSnafu { commit })?;
        let (headers, message) = raw.split_at(end);
        let mut copy =
            format!("tree {}\n", self._tree(&files)?).into_bytes();
        for line in headers.split(|byte| *byte == b'\n') {
            copy.extend(self._header(line)?);
        }
        copy.extend_from_slice(
            message.strip_prefix(b"\n").unwrap_or(message),
        );
        let new = git.feed(&Feed {
            args: &["hash-object", "-t", "commit", "-w", "--stdin"],
            bytes: &copy,
        })?;
        self.commits.insert(commit.into(), new);
        Ok(())
    }

    // only what git keeps is compared, so a bad write can't slip through
    fn _encrypt(&mut self, version: &Version<'_>) -> Result<()> {
        let Version { commit, file } = *version;
        if self.blobs.contains_key(&file.blob) {
            return Ok(());
        }
        let Source { git, signals, key } = self.source;
        signals.check()?;
        let path = &file.path;
        let old = git.bytes(&["cat-file", "blob", &file.blob])?;
        let plaintext = gpg_store::decrypt_bytes(&old)
            .context(LockedSnafu { commit, path })?;
        let sealed = gpg_store::encrypt(key, &plaintext)
            .context(SealingSnafu { commit, path })?;
        let blob = git.feed(&Feed {
            args: &STORE,
            bytes: &sealed,
        })?;
        let kept = git.bytes(&["cat-file", "blob", &blob])?;
        let opened = gpg_store::decrypt_bytes(&kept)
            .context(LockedSnafu { commit, path })?;
        ensure!(
            opened.as_slice() == plaintext.as_slice(),
            DifferentSnafu { commit, path }
        );
        self.blobs.insert(file.blob.clone(), blob);
        Ok(())
    }

    fn _tree(&self, files: &[File]) -> Result<String> {
        let mut entries = Vec::new();
        for file in files {
            let blob = self._blob(file)?;
            entries.extend_from_slice(
                format!("{} {blob}\t", file.mode).as_bytes(),
            );
            entries
                .extend_from_slice(file.path.as_os_str().as_bytes());
            entries.push(0);
        }
        let scratch = self.source.git.scratch()?;
        scratch.git.feed(&Feed {
            args: &["update-index", "-z", "--index-info"],
            bytes: &entries,
        })?;
        Ok(scratch.git.text(&["write-tree"])?)
    }

    fn _header(&self, line: &[u8]) -> Result<Vec<u8>> {
        if let Some(parent) = line.strip_prefix(PARENT) {
            let parent = String::from_utf8_lossy(parent);
            let new = self
                .commits
                .get(parent.as_ref())
                .context(MissingParentSnafu { parent })?;
            return Ok(format!("parent {new}\n").into_bytes());
        }
        // a signature is for the old commit, so it goes
        if COMMIT_HEADERS
            .iter()
            .any(|header| line.starts_with(header))
        {
            return Ok([line, b"\n"].concat());
        }
        Ok(Vec::new())
    }

    fn _compare(&self, commit: &str) -> Result<()> {
        let git = self.source.git;
        let old = tree::files(git, commit)?;
        let new = tree::files(git, _copied(&self.commits, commit)?)?;
        let mut same = old.len() == new.len();
        for (old, new) in old.iter().zip(&new) {
            same &= old.path == new.path
                && old.mode == new.mode
                && self._blob(old)? == new.blob;
        }
        ensure!(same, MismatchSnafu { commit });
        Ok(())
    }

    fn _blob(&self, file: &File) -> Result<&str> {
        if file.marker() {
            return Ok(&self.marker);
        }
        _copied(&self.blobs, &file.blob)
    }
}

fn _copied<'a>(
    copies: &'a HashMap<String, String>,
    object: &str,
) -> Result<&'a str> {
    copies
        .get(object)
        .map(String::as_str)
        .context(UncopiedSnafu { object })
}
