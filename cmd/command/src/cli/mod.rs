use crate::{bundle, clipboard, transfer::Operation, tui};
use clap::Parser;
use error::PrintSnafu;
use snafu::ResultExt;
use std::{
    io::{self, Write},
    path::PathBuf,
};

pub use error::Error;

mod error;

#[derive(Parser)]
#[command(
    name = "cpd",
    about = "Copy source files as a structured context bundle"
)]
struct BundleArgs {
    paths: Vec<PathBuf>,
    #[arg(long)]
    stdout: bool,
    #[arg(long, hide = true)]
    serve_clipboard: bool,
}

#[derive(Parser)]
#[command(about = "Interactive file operations")]
struct BrowseArgs {
    #[arg(help = "Starting source directory.", default_value = ".")]
    source: PathBuf,
    #[arg(
        help = "Starting destination directory (defaults to home)."
    )]
    destination: Option<PathBuf>,
}

pub fn run(operation: Option<Operation>) -> Result<(), Error> {
    if let Some(operation) = operation {
        let args = BrowseArgs::parse();
        return Ok(tui::run(tui::Start {
            operation,
            source: args.source,
            destination: args.destination,
        })?);
    }
    let args = BundleArgs::parse();
    if args.serve_clipboard {
        return Ok(clipboard::serve()?);
    }
    let bundle = bundle::build(&args.paths)?;
    for path in &bundle.skipped {
        eprintln!("excluded binary: {}", crate::path::label(path));
    }
    if args.stdout {
        io::stdout()
            .lock()
            .write_all(bundle.text.as_bytes())
            .context(PrintSnafu)?;
    } else {
        clipboard::copy(&bundle.text)?;
    }
    eprintln!(
        "{} files · {} bytes{}",
        bundle.files,
        bundle.text.len(),
        if args.stdout { "" } else { " · copied" }
    );
    Ok(())
}
