use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum Error {
    #[snafu(display(
        "set XDG_DATA_HOME or HOME to an absolute path"
    ))]
    Location,

    #[snafu(display("can't {operation} {}", path.display()))]
    File {
        operation: &'static str,
        path: PathBuf,
        source: io::Error,
    },

    #[snafu(display("{message}"))]
    Rule { message: &'static str },

    #[snafu(display("{} already exists", path.display()))]
    Collision { path: PathBuf },

    #[snafu(display("{} changed since it was opened", path.display()))]
    Changed { path: PathBuf },

    #[snafu(display("{} must be a private {} owned by the current user", path.display(), kind))]
    Permissions { path: PathBuf, kind: &'static str },

    #[snafu(display("can't verify the encrypted contents"))]
    Verification,

    #[snafu(display("can't communicate with Neovim"))]
    Editor { source: io::Error },

    #[snafu(display("can't start vlt's no-swap editor process"))]
    EditorScope { source: io::Error },

    #[snafu(display("can't open the protected editor. {details}"))]
    EditorLaunch { details: String },

    #[snafu(display("can't block hibernation while editing"))]
    SleepGuard { source: io::Error },

    #[snafu(display("import cancelled"))]
    ImportCancelled,

    #[snafu(display("Neovim exited with {status}"))]
    EditorExit { status: std::process::ExitStatus },

    #[snafu(display("can't read terminal input"))]
    Input { source: io::Error },

    #[snafu(display(
        "the vault isn't initialized, run secrets init"
    ))]
    NeedInit,

    #[snafu(display("the vault wasn't initialized"))]
    Declined,

    #[snafu(display("can't start secrets init"))]
    Secrets { source: io::Error },

    #[snafu(display("secrets init failed"))]
    InitFailed,

    #[snafu(display("can't write to the terminal"))]
    Output { source: io::Error },

    #[snafu(transparent)]
    Terminal { source: tui::Error },

    #[snafu(display("vlt is not initialized at {}. Run vlt init", path.display()))]
    Uninitialized { path: PathBuf },

    #[snafu(display("can't list GPG keys"))]
    Keys { source: gpg_store::KeysError },

    #[snafu(display("can't initialize the vlt recipient at {}", path.display()))]
    Initialize {
        path: PathBuf,
        source: gpg_store::StoreError,
    },

    #[snafu(display("can't read the vlt recipient at {}", path.display()))]
    Recipient {
        path: PathBuf,
        source: gpg_store::StoreError,
    },

    #[snafu(transparent)]
    Crypto { source: gpg_store::CryptoError },
}

pub type Result<T> = std::result::Result<T, Error>;
