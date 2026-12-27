use std::process::ExitCode;

mod browser;
mod cli;
mod config;
mod files;
mod gpg;

fn main() -> ExitCode {
    let Err(error) = cli::run() else {
        return ExitCode::SUCCESS;
    };
    // batch failures and GnuPG diagnostics span lines, so each line is
    // escaped on its own
    let chain = ::tui::error_chain(&error);
    let lines: Vec<_> =
        chain.lines().map(::tui::escape_control).collect();
    eprintln!("gpgyx: {}", lines.join("\n"));
    ExitCode::FAILURE
}
