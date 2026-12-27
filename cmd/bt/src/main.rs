mod agent;
mod bus;
mod cli;
mod info;
mod kind;
mod model;
mod operation;
mod scan;
mod screen;
mod worker;

use std::process::ExitCode;

fn main() -> ExitCode {
    let Err(error) = cli::run() else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "bt: {}",
        tui::escape_control(&tui::error_chain(&error))
    );
    ExitCode::FAILURE
}

#[cfg(test)]
#[path = "../tests/unit/fixtures.rs"]
mod fixtures;
