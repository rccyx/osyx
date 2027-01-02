mod error;

use crate::{app::Accounts, tui};
use clap::{Parser, Subcommand};
use error::{
    AnswerSnafu, DeclinedSnafu, InitFailedSnafu, NeedInitSnafu,
    PrintSnafu, SecretsSnafu,
};
use snafu::{ResultExt, ensure};
use std::{
    env,
    io::{self, IsTerminal, Write},
    path::PathBuf,
    process::Command,
};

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
        _ready()?;
        return Ok(tui::run()?);
    };
    match action {
        Action::Init { recipient } => {
            let accounts = Accounts::open()?;
            accounts.initialize(&recipient)?;
            let recipient = accounts.recipient()?;
            let mut stdout = io::stdout().lock();
            writeln!(stdout, "Store initialized for {recipient}")
                .context(PrintSnafu)
        }
        Action::List => {
            _ready()?;
            let accounts = Accounts::open()?;
            let mut stdout = io::stdout().lock();
            accounts
                .list()?
                .iter()
                .try_for_each(|name| writeln!(stdout, "{name}"))
                .context(PrintSnafu)
        }
    }
}

fn _ready() -> Result<(), Error> {
    if Accounts::open()?.initialized() {
        return Ok(());
    }
    ensure!(io::stdin().is_terminal(), NeedInitSnafu);
    ensure!(_agreed()?, DeclinedSnafu);
    let status = Command::new(_secrets())
        .arg("init")
        .status()
        .context(SecretsSnafu)?;
    ensure!(status.success(), InitFailedSnafu);
    Ok(())
}

fn _agreed() -> Result<bool, Error> {
    let mut stdout = io::stdout();
    write!(stdout, "Initialize the vault? [y/N] ")
        .and_then(|()| stdout.flush())
        .context(PrintSnafu)?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer).context(AnswerSnafu)?;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

fn _secrets() -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|dir| dir.join("secrets")))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| PathBuf::from("secrets"))
}
