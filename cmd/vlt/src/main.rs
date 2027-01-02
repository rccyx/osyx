mod browser;
mod editor;
mod error;
mod protection;
mod store;

use clap::{Parser, Subcommand};
use snafu::{ResultExt, ensure};
use std::{
    env,
    io::{self, IsTerminal, Write},
    path::PathBuf,
    process::{Command, ExitCode},
};
use store::Vlt;

#[derive(Parser)]
#[command(version, about)]
struct Args {
    #[command(subcommand)]
    command: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    /// Create the encrypted store and set its GPG recipient
    Init {
        /// Full fingerprint of the GPG encryption key
        #[arg(long, value_name = "FINGERPRINT")]
        recipient: Option<String>,
    },
    #[command(hide = true)]
    EditBuffer {
        #[arg(long)]
        create: bool,
        path: PathBuf,
    },
}

fn main() -> ExitCode {
    let outcome = match Args::parse().command {
        Some(Action::Init { recipient }) => {
            store::Vlt::initialize(recipient.as_deref())
        }
        Some(Action::EditBuffer { create, path }) => _open()
            .and_then(|vlt| {
                editor::open(
                    &vlt,
                    editor::Request {
                        create,
                        path: &path,
                    },
                )
            }),
        None => _open().and_then(|vlt| browser::run(&vlt)),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("vlt: {}", tui::error_chain(&error));
            ExitCode::FAILURE
        }
    }
}

fn _open() -> error::Result<Vlt> {
    match Vlt::open() {
        Ok(vlt) => Ok(vlt),
        Err(error::Error::Uninitialized { .. }) => {
            _ready()?;
            Vlt::open()
        }
        Err(error) => Err(error),
    }
}

fn _ready() -> error::Result<()> {
    ensure!(io::stdin().is_terminal(), error::NeedInitSnafu);
    ensure!(_agreed()?, error::DeclinedSnafu);
    let status = Command::new(_secrets())
        .arg("init")
        .status()
        .context(error::SecretsSnafu)?;
    ensure!(status.success(), error::InitFailedSnafu);
    Ok(())
}

fn _agreed() -> error::Result<bool> {
    let mut stdout = io::stdout();
    write!(stdout, "Initialize the vault? [y/N] ")
        .and_then(|()| stdout.flush())
        .context(error::OutputSnafu)?;
    let mut answer = String::new();
    io::stdin()
        .read_line(&mut answer)
        .context(error::InputSnafu)?;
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
