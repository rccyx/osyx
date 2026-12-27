mod browser;
mod catalog;
mod error;
mod import;
mod settings;
mod system;

use clap::{Parser, Subcommand};
use error::{Error, PrintSnafu};
use snafu::ResultExt;
use std::{
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    #[command(about = "Browse and configure installed fonts")]
    Set,
    #[command(about = "Show GTK settings and Fontconfig matches")]
    Show,
    #[command(about = "Import local font files")]
    Import {
        #[arg(required = true)]
        files: Vec<PathBuf>,
    },
}

fn main() -> ExitCode {
    let Err(error) = _run() else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "font: {}",
        tui::escape_control(&tui::error_chain(&error))
    );
    ExitCode::FAILURE
}

fn _run() -> Result<(), Error> {
    match Cli::parse().command {
        None | Some(Action::Set) => Ok(browser::run()?),
        Some(Action::Show) => _print(settings::read()),
        Some(Action::Import { files }) => {
            let installed =
                import::Plan::inspect(&files)?.install()?;
            _print(installed.files.iter().map(|path| path.display()))
        }
    }
}

fn _print<T: std::fmt::Display>(
    lines: impl IntoIterator<Item = T>,
) -> Result<(), Error> {
    let mut stdout = io::stdout().lock();
    lines
        .into_iter()
        .try_for_each(|line| writeln!(stdout, "{line}"))
        .context(PrintSnafu)
}
