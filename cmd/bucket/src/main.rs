use std::process::ExitCode;

mod cli;
#[cfg(test)]
#[path = "../tests/integration/mod.rs"]
mod integration;
mod remote;
mod transfer;
mod tui;

#[tokio::main]
async fn main() -> ExitCode {
    let Err(error) = cli::run().await else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "bucket: {}",
        ::tui::escape_control(&::tui::error_chain(&error))
    );
    ExitCode::FAILURE
}
