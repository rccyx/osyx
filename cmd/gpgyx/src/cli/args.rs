use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    about = "OpenPGP files and directories. Run without a command to browse."
)]
pub(super) struct Args {
    #[arg(
        help = "Fail when a credential would require interactive input.",
        long,
        global = true,
        conflicts_with = "passphrase_fd"
    )]
    pub(super) no_prompt: bool,
    #[arg(
        help = "Read the passphrase from an inherited file descriptor.",
        long,
        global = true,
        value_parser = clap::value_parser!(i32).range(3..)
    )]
    pub(super) passphrase_fd: Option<i32>,
    #[command(subcommand)]
    pub(super) action: Option<Action>,
}

#[derive(Subcommand)]
pub(super) enum Action {
    #[command(about = concat!(
        "Encrypt each selected file or directory ",
        "with your default key."
    ))]
    Encrypt(Encryption),
    #[command(about = "Restore each input as a file or directory.")]
    Decrypt(Decryption),
    #[command(about = "Show what can open an encrypted file.")]
    Inspect { path: PathBuf },
    #[command(
        about = "Create detached signatures, or clear-sign text with --clear."
    )]
    Sign(Signing),
    #[command(
        about = "Verify a signature and show the signer fingerprint."
    )]
    Verify(Verification),
    #[command(about = "Browse the `GnuPG` keyring.")]
    Keys {
        #[command(subcommand)]
        action: KeyAction,
    },
    #[command(about = "Read or change gpgyx configuration.")]
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
}

#[derive(clap::Args)]
pub(super) struct Encryption {
    #[arg(
        help = "Use a file passphrase instead of a recipient key.",
        long,
        conflicts_with = "to"
    )]
    pub(super) passphrase: bool,
    #[arg(
        help = concat!(
            "Use this full fingerprint for this run. ",
            "Repeat for several keys."
        ),
        long
    )]
    pub(super) to: Vec<String>,
    #[arg(
        help = "Confirm removal of each source after encryption succeeds.",
        long
    )]
    pub(super) yes: bool,
    #[arg(required = true)]
    pub(super) paths: Vec<PathBuf>,
}

#[derive(clap::Args)]
pub(super) struct Decryption {
    #[arg(help = "Write one decrypted payload to stdout.", long)]
    pub(super) stdout: bool,
    #[arg(
        help = concat!(
            "Confirm removal of each ciphertext ",
            "after restoration succeeds."
        ),
        long,
        conflicts_with = "stdout"
    )]
    pub(super) yes: bool,
    #[arg(required = true)]
    pub(super) paths: Vec<PathBuf>,
}

#[derive(clap::Args)]
pub(super) struct Signing {
    #[arg(long)]
    pub(super) key: Option<String>,
    #[arg(long)]
    pub(super) clear: bool,
    #[arg(required = true)]
    pub(super) paths: Vec<PathBuf>,
}

#[derive(clap::Args)]
pub(super) struct Verification {
    pub(super) signature: PathBuf,
    pub(super) file: Option<PathBuf>,
}

#[derive(Subcommand)]
pub(super) enum KeyAction {
    List,
}

#[derive(Subcommand)]
pub(super) enum ConfigAction {
    #[command(about = concat!(
        "Show the saved fingerprint or replace it ",
        "explicitly with --yes."
    ))]
    DefaultKey(DefaultKey),
}

#[derive(clap::Args)]
pub(super) struct DefaultKey {
    pub(super) fingerprint: Option<String>,
    #[arg(long, requires = "fingerprint")]
    pub(super) yes: bool,
}
