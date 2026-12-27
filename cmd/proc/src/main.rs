use clap::Parser;
use std::process::ExitCode;

mod ui;

#[derive(Parser)]
#[command(
    version,
    about = "Lightweight Linux process and resource manager"
)]
struct Cli {}

fn main() -> ExitCode {
    Cli::parse();
    let Err(error) = ui::run() else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "proc: {}",
        tui::escape_control(&tui::error_chain(&error))
    );
    ExitCode::FAILURE
}
