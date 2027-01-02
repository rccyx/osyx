use std::process::ExitCode;

mod cli;
mod error;
mod git;
mod init;
mod migrate;
mod signals;

fn main() -> ExitCode {
    let Err(error) = cli::run() else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "secrets: {}",
        tui::escape_control(&tui::error_chain(&error))
    );
    ExitCode::FAILURE
}
