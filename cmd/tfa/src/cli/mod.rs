mod error;

use crate::{app::Accounts, tui};
use clap::{Parser, Subcommand};
use error::PrintSnafu;
use snafu::ResultExt;
use std::io::{self, Write};

pub use error::Error;

#[derive(Parser)]
#[command(
    name = "tfa",
    about = "GPG encrypted authenticator, no command opens the TUI"
)]
struct Args {
    #[command(subcommand)]
    command: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    #[command(
        about = "Initialize encrypted storage using an explicit full fingerprint."
    )]
    Init {
        #[arg(long)]
        recipient: String,
    },
    #[command(
        about = "List account names without decrypting secrets."
    )]
    List,
}

pub fn run() -> Result<(), Error> {
    let Some(action) = Args::parse().command else {
        return Ok(tui::run()?);
    };
    let accounts = Accounts::open()?;
    let mut stdout = io::stdout().lock();
    match action {
        Action::Init { recipient } => {
            accounts.initialize(&recipient)?;
            let recipient = accounts.recipient()?;
            writeln!(stdout, "Store initialized for {recipient}")
                .context(PrintSnafu)
        }
        Action::List => accounts
            .list()?
            .iter()
            .try_for_each(|name| writeln!(stdout, "{name}"))
            .context(PrintSnafu),
    }
}
