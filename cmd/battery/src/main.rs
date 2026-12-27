use std::process::ExitCode;

#[cfg(test)]
#[path = "../tests/unit/fixture.rs"]
mod fixture;
mod power;
mod tui;

fn main() -> ExitCode {
    let Err(error) = tui::run() else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "battery: {}",
        ::tui::escape_control(&::tui::error_chain(&error))
    );
    ExitCode::FAILURE
}
