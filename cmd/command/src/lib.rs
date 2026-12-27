use std::process::ExitCode;

pub use transfer::Operation;

mod bundle;
mod cli;
mod clipboard;
mod path;
mod transfer;
mod tui;

#[must_use]
pub fn run(operation: Option<Operation>) -> ExitCode {
    let Err(error) = cli::run(operation) else {
        return ExitCode::SUCCESS;
    };
    let name = operation.map_or("cpd", Operation::command);
    eprintln!(
        "{name}: {}",
        ::tui::escape_control(&::tui::error_chain(&error))
    );
    ExitCode::FAILURE
}
