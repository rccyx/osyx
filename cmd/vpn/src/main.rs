use std::process::ExitCode;

mod app;
mod cli;
mod profile;
mod screen;
mod tunnel;

const INTERFACE: &str = "wg-vault";

const MAX_CONFIG: usize = 256 * 1024;

fn main() -> ExitCode {
    cli::run()
}
