use std::process::ExitCode;

fn main() -> ExitCode {
    let Err(error) = audio::run() else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "audio: {}",
        tui::escape_control(&tui::error_chain(&error))
    );
    ExitCode::FAILURE
}
