mod auth;
mod browser;
mod error;
mod finger;
mod privilege;
mod reader;

use clap::{Parser, Subcommand};
use error::{Error, PrintSnafu, RuntimeSnafu};
use reader::Reader;
use snafu::ResultExt;
use std::{
    io::{self, Write},
    process::ExitCode,
};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    Status,

    #[command(name = "__root", hide = true)]
    Root {
        #[command(subcommand)]
        root: privilege::Root,
    },
}

fn main() -> ExitCode {
    let Err(error) = _run() else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "fp: {}",
        tui::escape_control(&tui::error_chain(&error))
    );
    ExitCode::FAILURE
}

fn _run() -> Result<(), Error> {
    match Cli::parse().command {
        None => Ok(browser::run()?),
        Some(Command::Status) => _status(),
        Some(Command::Root { root }) => Ok(privilege::serve(root)?),
    }
}

fn _status() -> Result<(), Error> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context(RuntimeSnafu)?;
    let readers = runtime.block_on(reader::inventory())?;
    let mut lines = Vec::new();
    if readers.is_empty() {
        lines.push("No fingerprint reader detected".to_owned());
    }
    for reader in &readers {
        _reader(&mut lines, reader);
    }
    lines.extend(auth::report());
    let mut output = io::stdout().lock();
    for line in lines {
        writeln!(output, "{line}").context(PrintSnafu)?;
    }
    Ok(())
}

fn _reader(lines: &mut Vec<String>, reader: &Reader) {
    lines.push(format!("{} · {}", reader.name, reader.scan));
    match &reader.enrolled {
        Ok(fingers) if fingers.is_empty() => {
            lines.push("  No enrolled fingers".to_owned());
        }
        Ok(fingers) => {
            lines.extend(
                fingers.iter().map(|finger| format!("  {finger}")),
            );
        }
        Err(error) => lines.push(format!(
            "  Enrolled fingers unavailable · {}",
            tui::error_chain(error)
        )),
    }
}
