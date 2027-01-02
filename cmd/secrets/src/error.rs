use crate::git;
use gpg_store::{CryptoError, InvalidFingerprint, StoreError};
use snafu::Snafu;
use std::{io, path::PathBuf, str::Utf8Error};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum Error {
    #[snafu(display(
        "set XDG_DATA_HOME or HOME to an absolute path"
    ))]
    Location,

    #[snafu(display("{} isn't a Git repository", root.display()))]
    NoRepository { root: PathBuf },

    #[snafu(display(
        "{} has no branch checked out",
        root.display()
    ))]
    NoBranch { root: PathBuf },

    #[snafu(display("{branch} has no commits yet"))]
    NoCommits { branch: String },

    #[snafu(display("{commit} has no .gpg-id"))]
    NoKey { commit: String },

    #[snafu(display("the .gpg-id of {commit} isn't text"))]
    KeyEncoding { commit: String, source: Utf8Error },

    #[snafu(display("the .gpg-id of {commit} is invalid"))]
    InvalidKey {
        commit: String,
        source: InvalidFingerprint,
    },

    #[snafu(display("everything is already encrypted for {key}"))]
    SameKey { key: String },

    #[snafu(display("can't move to this key"))]
    UnusableKey { source: StoreError },

    #[snafu(display(
        "there's already a branch called {name}, rename or delete it"
    ))]
    BranchTaken { name: String },

    #[snafu(display(
        "{} isn't committed yet, or changed meanwhile",
        path.display()
    ))]
    Uncommitted { path: PathBuf },

    #[snafu(display(
        "{} in commit {commit} isn't an encrypted file",
        path.display()
    ))]
    Foreign { commit: String, path: PathBuf },

    #[snafu(display(
        "can't open {} from commit {commit}",
        path.display()
    ))]
    Locked {
        commit: String,
        path: PathBuf,
        source: CryptoError,
    },

    #[snafu(display(
        "can't encrypt {} from commit {commit}",
        path.display()
    ))]
    Sealing {
        commit: String,
        path: PathBuf,
        source: CryptoError,
    },

    #[snafu(display(
        "{} from commit {commit} came back different",
        path.display()
    ))]
    Different { commit: String, path: PathBuf },

    #[snafu(display("commit {commit} can't be copied"))]
    Commit { commit: String },

    #[snafu(display(
        "commit {parent} isn't here, the history is cut off"
    ))]
    MissingParent { parent: String },

    #[snafu(display("{object} has no copy in the new history"))]
    Uncopied { object: String },

    #[snafu(display(
        "the new history doesn't match the old one at {commit}"
    ))]
    Mismatch { commit: String },

    #[snafu(display(
        "can't switch {branch}, it may have a new commit. Run it again"
    ))]
    Moved { branch: String, source: git::Error },

    #[snafu(display("stopped, nothing changed"))]
    Interrupted,

    #[snafu(display("can't wait for Ctrl+C"))]
    Signals { source: nix::Error },

    #[snafu(display("can't {operation} {}", path.display()))]
    File {
        operation: &'static str,
        path: PathBuf,
        source: io::Error,
    },

    #[snafu(display(
        "{failure}. .gpg-id couldn't be put back, run it again"
    ))]
    Stranded {
        failure: String,
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },

    #[snafu(display(
        "the new history is in place but the folder isn't, \
         run it again to finish"
    ))]
    Unfinished {
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },

    #[snafu(display(
        "{remote} has commits that aren't here, pull them first"
    ))]
    Behind { remote: String },

    #[snafu(display(
        "everything moved, but the push failed. Run the two \
         commands above once it works again"
    ))]
    Push { source: git::Error },

    #[snafu(display("can't read the answer"))]
    Answer { source: io::Error },

    #[snafu(display("can't write to stdout"))]
    Print { source: io::Error },

    #[snafu(display("can't create {}", path.display()))]
    Create { path: PathBuf, source: io::Error },

    #[snafu(display("can't list GPG secret keys"))]
    Keys { source: gpg_store::KeysError },

    #[snafu(display("can't start gpg to generate a vault key"))]
    Generate { source: io::Error },

    #[snafu(display("gpg couldn't generate a vault key"))]
    Generated,

    #[snafu(display("the new vault key isn't usable yet"))]
    MissingKey,

    #[snafu(display("can't initialize the vault"))]
    Store { source: StoreError },

    #[snafu(display(
        "several GPG keys are available, run secrets init in a \
         terminal or pass --recipient"
    ))]
    NeedTerminal,

    #[snafu(display("choose one of the listed key numbers"))]
    Choice,

    #[snafu(transparent)]
    Git { source: git::Error },
}
