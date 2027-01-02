mod awww;
mod error;
mod gallery;
mod library;
mod portal;
mod thumbnail;

use clap::{Parser, Subcommand};
use error::{EmptySnafu, Error};
use snafu::OptionExt;
use std::{path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    #[command(about = "apply an image on all outputs")]
    Set { file: PathBuf },
    #[command(
        about = "apply a random image from the gallery directory"
    )]
    Random,
    #[command(
        about = "answer apps that set the wallpaper, D-Bus starts it"
    )]
    Portal,
}

fn main() -> ExitCode {
    let Err(error) = _run() else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "wallpaper: {}",
        tui::escape_control(&tui::error_chain(&error))
    );
    ExitCode::FAILURE
}

fn _run() -> Result<(), Error> {
    match Cli::parse().command {
        None => Ok(gallery::run(library::root()?)?),
        Some(Action::Set { file }) => Ok(awww::apply(&file)?),
        Some(Action::Random) => _random(),
        Some(Action::Portal) => Ok(portal::serve()?),
    }
}

fn _random() -> Result<(), Error> {
    let root = library::root()?;
    let files = library::scan(&root)?;
    let file = files
        .get(rand::random_range(0..files.len().max(1)))
        .context(EmptySnafu { path: &root })?;
    Ok(awww::apply(file)?)
}
