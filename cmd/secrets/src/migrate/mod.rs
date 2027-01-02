mod folder;
mod history;
mod push;
mod tree;

use crate::{
    error::{
        BranchTakenSnafu, MovedSnafu, NoBranchSnafu, NoCommitsSnafu,
        NoRepositorySnafu, Result, SameKeySnafu, StrandedSnafu,
        UnfinishedSnafu, UnusableKeySnafu,
    },
    git::{Feed, Git},
    signals::Signals,
};
use folder::Update;
use history::Source;
use push::Branches;
use snafu::{IntoError, OptionExt, ResultExt, ensure};
use std::path::Path;

pub use push::Push;

#[derive(Clone, Copy)]
pub struct Request<'a> {
    pub root: &'a Path,
    pub key: &'a str,
}

pub struct Moved {
    pub key: String,
    pub old_branch: String,
    pub commits: String,
    pub files: usize,
    _git: Git,
    _branch: String,
    _old: String,
}

struct Start<'a> {
    git: &'a Git,
    branch: String,
    head: String,
}

// what's settled before anything is touched
struct Plan<'a> {
    start: &'a Start<'a>,
    key: String,
    old_branch: String,
}

// the old history, from the moment of the switch until the folder is done
const UNFINISHED: &str = "refs/secrets-migrate/unfinished";

const HEADS: &str = "refs/heads/";

const KEY_ID: usize = 16;

pub fn run(request: Request<'_>, signals: &Signals) -> Result<Moved> {
    let git = Git::new(request.root);
    let start = _start(&git)?;
    let old = match _commit(&git, UNFINISHED)? {
        Some(old) if old != start.head => old,
        // the power went away before the switch really happened
        unswitched => {
            if let Some(old) = unswitched {
                git.bytes(&["update-ref", "-d", UNFINISHED, &old])?;
            }
            Plan::_new(&start, request.key)?._carry_out(signals)?;
            start.head.clone()
        }
    };
    let old_branch = _old_branch(&tree::key(&git, &old)?);
    _finish(&git, &old).context(UnfinishedSnafu)?;
    let head = _head(&git, &start.branch)?;
    Ok(Moved {
        key: tree::key(&git, &head)?,
        old_branch,
        commits: git.text(&["rev-list", "--count", &head])?,
        files: tree::files(&git, &head)?
            .iter()
            .filter(|file| !file.marker())
            .count(),
        _branch: start.branch,
        _git: git,
        _old: old,
    })
}

impl Moved {
    pub fn push(&self) -> Result<Option<Push<'_>>> {
        push::plan(
            &self._git,
            Branches {
                branch: &self._branch,
                old_branch: &self.old_branch,
                old: &self._old,
            },
        )
    }
}

fn _start(git: &Git) -> Result<Start<'_>> {
    let root = git.root();
    ensure!(root.join(".git").is_dir(), NoRepositorySnafu { root });
    let branch = git
        .find(&["symbolic-ref", "--quiet", "HEAD"])?
        .and_then(|name| name.strip_prefix(HEADS).map(str::to_owned))
        .context(NoBranchSnafu { root })?;
    let head = _head(git, &branch)?;
    Ok(Start { git, branch, head })
}

impl<'a> Plan<'a> {
    fn _new(start: &'a Start<'a>, key: &str) -> Result<Self> {
        let Start { git, branch, head } = start;
        let current = tree::key(git, head)?;
        if let Ok(key) = gpg_store::fingerprint(key) {
            ensure!(key != current, SameKeySnafu { key });
        }
        let old_branch = _old_branch(&current);
        let taken = _commit(git, &format!("{HEADS}{old_branch}"))?;
        ensure!(
            taken.is_none_or(|commit| commit == *head),
            BranchTakenSnafu { name: old_branch }
        );
        folder::unchanged(git, head)?;
        push::plan(
            git,
            Branches {
                branch,
                old_branch: &old_branch,
                old: head,
            },
        )?;
        Ok(Self {
            start,
            key: gpg_store::check_recipient(key)
                .context(UnusableKeySnafu)?,
            old_branch,
        })
    }

    fn _carry_out(&self, signals: &Signals) -> Result<()> {
        let Err(error) = self._rewrite(signals) else {
            return Ok(());
        };
        let Start { git, branch, .. } = self.start;
        match _put_back(git, branch) {
            Ok(()) => Err(error),
            Err(stranded) => Err(StrandedSnafu {
                failure: error.to_string(),
            }
            .into_error(stranded)),
        }
    }

    fn _rewrite(&self, signals: &Signals) -> Result<()> {
        let Start { git, head, .. } = self.start;
        folder::take_marker(git)?;
        let new = history::rewrite(
            Source {
                git,
                signals,
                key: &self.key,
            },
            head,
        )?;
        folder::unchanged(git, head)?;
        signals.check()?;
        self._switch(&new)
    }

    // all three or none, and only while the branch is where it was
    fn _switch(&self, new: &str) -> Result<()> {
        let Start { git, branch, head } = self.start;
        let kept = format!("{HEADS}{}", self.old_branch);
        let keep = match _commit(git, &kept)? {
            Some(_) => "verify",
            None => "create",
        };
        let steps = format!(
            "start\n\
             create {UNFINISHED} {head}\n\
             {keep} {kept} {head}\n\
             update {HEADS}{branch} {new} {head}\n\
             prepare\n\
             commit\n"
        );
        git.feed(&Feed {
            args: &["update-ref", "--stdin"],
            bytes: steps.as_bytes(),
        })
        .context(MovedSnafu { branch })?;
        Ok(())
    }
}

fn _finish(git: &Git, old: &str) -> Result<()> {
    let new = git.text(&["rev-parse", "--verify", "HEAD"])?;
    folder::update(git, Update { old, new: &new })?;
    git.bytes(&["update-ref", "-d", UNFINISHED, old])?;
    Ok(())
}

// whatever the branch says now, somebody else could have moved it
fn _put_back(git: &Git, branch: &str) -> Result<()> {
    folder::put_marker(git, &_head(git, branch)?)
}

fn _head(git: &Git, branch: &str) -> Result<String> {
    _commit(git, &format!("{HEADS}{branch}"))?
        .context(NoCommitsSnafu { branch })
}

fn _commit(
    git: &Git,
    name: &str,
) -> std::result::Result<Option<String>, crate::git::Error> {
    git.find(&["rev-parse", "--verify", "--quiet", name])
}

// the key ID gpg shows, newer 64 digit fingerprints have it in front
fn _old_branch(key: &str) -> String {
    let id = if key.len() == 64 {
        key.get(..KEY_ID)
    } else {
        key.get(key.len().saturating_sub(KEY_ID)..)
    };
    format!("old-{}", id.unwrap_or(key))
}
