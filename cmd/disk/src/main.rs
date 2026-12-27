use clap::Parser;
use error::DirectorySnafu;
use snafu::ResultExt;
use std::{env, path::PathBuf, process::ExitCode};

mod error;
mod filesystem;
mod health;
mod scan;
mod tui;

#[derive(Parser)]
#[command(
    about = "Read-only disk usage browser and drive health dashboard"
)]
struct Args {
    #[arg(
        help = "Directory to browse, defaults to your home directory"
    )]
    path: Option<PathBuf>,
}

fn main() -> ExitCode {
    let Err(error) = _run() else {
        return ExitCode::SUCCESS;
    };
    let chain = ::tui::error_chain(&error);
    eprintln!("disk: {}", ::tui::escape_control(&chain));
    ExitCode::FAILURE
}

fn _run() -> Result<(), error::Error> {
    let root = match Args::parse().path.or_else(_home) {
        Some(root) => root,
        None => env::current_dir().context(DirectorySnafu)?,
    };
    tui::run(&root)?;
    Ok(())
}

fn _home() -> Option<PathBuf> {
    env::var_os("HOME").map(PathBuf::from)
}
