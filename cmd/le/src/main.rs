mod envfile;
mod error;
mod picker;
mod shell;

use clap::Parser;
use error::{Error, NoIntegrationSnafu, PrintSnafu};
use shell::{Export, Format, Shell};
use snafu::{OptionExt, ResultExt};
use std::{
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};

#[derive(Parser)]
#[command(
    version,
    about = "Load dotenv files into the current shell"
)]
struct Args {
    file: Option<PathBuf>,
    #[arg(long, value_enum, conflicts_with_all = ["file", "format"])]
    shell_init: Option<Shell>,
    #[arg(long, value_enum, hide = true)]
    format: Option<Format>,
}

fn main() -> ExitCode {
    let Err(error) = _run() else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "le: {}",
        tui::escape_control(&tui::error_chain(&error))
    );
    ExitCode::FAILURE
}

fn _run() -> Result<(), Error> {
    let args = Args::parse();
    let mut output = io::stdout().lock();
    if let Some(shell) = args.shell_init {
        return output
            .write_all(shell.script().as_bytes())
            .context(PrintSnafu);
    }
    // only the shell function passes a format, so a bare run can't export
    let format = args.format.context(NoIntegrationSnafu)?;
    let selection = match args.file {
        Some(path) => {
            let paths = vec![path];
            let bindings = envfile::load(&paths)?;
            Some(envfile::Selection { paths, bindings })
        }
        None => picker::run()?,
    };
    let Some(selection) = selection else {
        return Ok(());
    };
    let export = Export {
        format,
        selection: &selection,
    };
    Ok(shell::write(&mut output, export)?)
}
