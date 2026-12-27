mod browser;
mod editor;
mod error;
mod protection;
mod store;

use clap::{Parser, Subcommand};
use std::{path::PathBuf, process::ExitCode};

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
        Some(Action::EditBuffer { create, path }) => {
            store::Vlt::open().and_then(|vlt| {
                editor::open(
                    &vlt,
                    editor::Request {
                        create,
                        path: &path,
                    },
                )
            })
        }
        None => store::Vlt::open().and_then(|vlt| browser::run(&vlt)),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("vlt: {}", tui::error_chain(&error));
            ExitCode::FAILURE
        }
    }
}
