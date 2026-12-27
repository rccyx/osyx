mod browser;
mod cli;
mod hardware;
mod image;
mod screen;
mod storage;

use std::process::ExitCode;

fn main() -> ExitCode {
    let Err(error) = cli::run() else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "usb: {}",
        tui::escape_control(&tui::error_chain(&error))
    );
    ExitCode::FAILURE
}
