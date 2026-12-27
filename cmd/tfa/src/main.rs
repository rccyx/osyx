use std::process::ExitCode;

mod app;
mod cli;
mod clipboard;
mod otp;
mod tui;

fn main() -> ExitCode {
    let Err(error) = cli::run() else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "tfa: {}",
        ::tui::escape_control(&::tui::error_chain(&error))
    );
    ExitCode::FAILURE
}
