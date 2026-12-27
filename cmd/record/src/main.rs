mod capture;
mod cli;
mod config;
mod desktop;
mod geometry;
mod media;
mod portal;
mod region;
mod report;
mod session;
mod source;

use clap::Parser;
use std::process::ExitCode;

fn main() -> ExitCode {
    let Err(error) = session::run(cli::Args::parse()) else {
        return ExitCode::SUCCESS;
    };
    eprintln!("record: {}", report::chain(&error));
    ExitCode::FAILURE
}
