mod bus;
mod cli;
mod journal;
mod model;
mod screen;

use std::process::ExitCode;

fn main() -> ExitCode {
    let Err(error) = cli::run() else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "svc: {}",
        tui::escape_control(&tui::error_chain(&error))
    );
    ExitCode::FAILURE
}
