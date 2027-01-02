use crate::{
    InvalidFingerprint, InvalidName, KeysError, Name,
    crypto::Error as CryptoError,
};
use snafu::Snafu;
use std::{io, path::PathBuf};
use tempfile::PersistError;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("invalid store namespace"))]
    Namespace { source: InvalidName },

    #[snafu(display("encrypted store {} isn't initialized", dir.display()))]
    NotInitialized { dir: PathBuf },

    #[snafu(display("can't inspect {}", path.display()))]
    Inspect { path: PathBuf, source: io::Error },

    #[snafu(display(
        "store directory {} must be owned by you, mode 0700, and not a symlink",
        dir.display()
    ))]
    InsecureDirectory { dir: PathBuf },

    #[snafu(display("can't create store directory {}", dir.display()))]
    Create { dir: PathBuf, source: io::Error },

    #[snafu(display("can't open {}", path.display()))]
    Open { path: PathBuf, source: io::Error },

    #[snafu(display(
        "{} must be a regular file owned by you",
        path.display()
    ))]
    InsecureFile { path: PathBuf },

    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("{} holds an invalid recipient", path.display()))]
    Recipient {
        path: PathBuf,
        source: InvalidFingerprint,
    },

    #[snafu(display("initialization requires a GPG fingerprint"))]
    RecipientRequired,

    #[snafu(display("invalid GPG recipient"))]
    Fingerprint { source: InvalidFingerprint },

    #[snafu(display(
        concat!(
            "store is encrypted to {}, initialization never ",
            "changes the recipient",
        ),
        current
    ))]
    RecipientChanged { current: String },

    #[snafu(display("can't check the GPG recipient"))]
    Keys { source: KeysError },

    #[snafu(display(
        "no secret key {fingerprint} has a usable encryption subkey"
    ))]
    UnusableKey { fingerprint: String },

    #[snafu(display("can't encrypt for {recipient}"))]
    Encrypt {
        recipient: String,
        source: CryptoError,
    },

    #[snafu(display("can't decrypt with {recipient}"))]
    Probe {
        recipient: String,
        source: CryptoError,
    },

    #[snafu(display(
        "{recipient} didn't return the data it was given"
    ))]
    Unproven { recipient: String },

    #[snafu(display("can't decrypt {}", path.display()))]
    Decrypt { path: PathBuf, source: CryptoError },

    #[snafu(display(
        "decrypting the new {} didn't return the original data",
        path.display()
    ))]
    Verification { path: PathBuf },

    #[snafu(display("can't write a temporary file in {}", dir.display()))]
    Temporary { dir: PathBuf, source: io::Error },

    #[snafu(display("can't publish {}", path.display()))]
    Publish { path: PathBuf, source: PersistError },

    #[snafu(display("entry {name} already exists"))]
    Exists { name: Name },

    #[snafu(display("entry {name} doesn't exist"))]
    Missing { name: Name },

    #[snafu(display("can't list {}", dir.display()))]
    List { dir: PathBuf, source: io::Error },

    #[snafu(display("{} has an invalid entry name", path.display()))]
    InvalidEntry { path: PathBuf, source: InvalidName },

    #[snafu(display("can't remove {}", path.display()))]
    Remove { path: PathBuf, source: io::Error },

    #[snafu(display("can't sync {}", dir.display()))]
    Sync { dir: PathBuf, source: io::Error },
}
