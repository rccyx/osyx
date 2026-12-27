use std::process::ExitCode;

mod cli;
mod model;
mod prompt;
mod qr;
mod readout;
mod tui;
mod wireless;

fn main() -> ExitCode {
    let Err(error) = cli::run() else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "net: {}",
        ::tui::escape_control(&::tui::error_chain(&error))
    );
    ExitCode::FAILURE
}
