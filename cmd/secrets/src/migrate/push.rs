use crate::{
    error::{BehindSnafu, Result},
    git::{Error as GitError, Git},
};
use snafu::ensure;

#[derive(Clone, Copy)]
pub struct Branches<'a> {
    pub branch: &'a str,
    pub old_branch: &'a str,
    pub old: &'a str,
}

pub struct Push<'a> {
    _git: &'a Git,
    _remote: String,
    _old: String,
    _new: String,
    _lease: String,
}

const HEADS: &str = "refs/heads/";

// none when nothing of this branch is ever pushed
pub fn plan<'a>(
    git: &'a Git,
    branches: Branches<'_>,
) -> Result<Option<Push<'a>>> {
    let Branches {
        branch,
        old_branch,
        old,
    } = branches;
    let remote = _setting(git, &format!("branch.{branch}.remote"))?;
    let target = _setting(git, &format!("branch.{branch}.merge"))?;
    let (Some(remote), Some(target)) = (remote, target) else {
        return Ok(None);
    };
    if remote == "." {
        return Ok(None);
    }
    let known = _known(git, branch)?;
    if let Some(known) = &known {
        let here =
            git.find(&["merge-base", "--is-ancestor", known, old])?;
        ensure!(here.is_some(), BehindSnafu { remote: &remote });
    }
    let known = known.unwrap_or_default();
    Ok(Some(Push {
        _git: git,
        _remote: remote,
        _old: format!("{HEADS}{old_branch}:{HEADS}{old_branch}"),
        _new: format!("{HEADS}{branch}:{target}"),
        _lease: format!("--force-with-lease={target}:{known}"),
    }))
}

impl Push<'_> {
    pub fn remote(&self) -> &str {
        &self._remote
    }

    pub fn old_command(&self) -> String {
        self._shown(&self._old_args())
    }

    pub fn new_command(&self) -> String {
        self._shown(&self._new_args())
    }

    // the old history has to be safe before anything gets replaced
    pub fn old(&self) -> std::result::Result<(), GitError> {
        self._git.push(&self._old_args())
    }

    pub fn current(&self) -> std::result::Result<(), GitError> {
        self._git.push(&self._new_args())
    }

    fn _old_args(&self) -> [&str; 4] {
        ["push", "--", &self._remote, &self._old]
    }

    fn _new_args(&self) -> [&str; 5] {
        ["push", &self._lease, "--", &self._remote, &self._new]
    }

    fn _shown(&self, args: &[&str]) -> String {
        format!(
            "git -C {} {}",
            self._git.root().display(),
            args.join(" ")
        )
    }
}

fn _setting(git: &Git, name: &str) -> Result<Option<String>> {
    Ok(git
        .find(&["config", "--get", name])?
        .filter(|value| !value.is_empty()))
}

// where the remote's branch was when it was last seen
fn _known(git: &Git, branch: &str) -> Result<Option<String>> {
    let upstream = git.text(&[
        "for-each-ref",
        "--format=%(upstream)",
        &format!("{HEADS}{branch}"),
    ])?;
    if upstream.is_empty() {
        return Ok(None);
    }
    Ok(git.find(&["rev-parse", "--verify", "--quiet", &upstream])?)
}
