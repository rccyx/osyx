use crate::{
    delay::Delay,
    queue::{Draft, Queue},
};
use clap::{Parser, Subcommand};
use error::Error;
use std::process::ExitCode;

mod agenda;
mod clock;
mod delay;
mod delivery;
mod error;
mod queue;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    #[arg(requires = "message")]
    delay: Option<Delay>,
    /// Reminder message.
    #[arg(requires = "delay")]
    message: Option<String>,
}

#[derive(Subcommand)]
enum Command {
    Serve,
}

fn main() -> ExitCode {
    let Err(error) = _run(Cli::parse()) else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "reminders: {}",
        tui::escape_control(&tui::error_chain(&error))
    );
    ExitCode::FAILURE
}

// clap requires the delay and message together, so one without the
// other never reaches here
fn _run(cli: Cli) -> Result<(), Error> {
    let mut queue = Queue::open()?;
    if matches!(cli.command, Some(Command::Serve)) {
        return Ok(delivery::run(&mut queue)?);
    }
    let (Some(delay), Some(message)) = (cli.delay, cli.message)
    else {
        return Ok(agenda::run(&queue)?);
    };
    let due = clock::deadline(clock::now()?, delay);
    let scheduled = clock::stamp(due)?;
    let id = queue.add(&Draft { message, due })?;
    _saved(id, &scheduled);
    Ok(())
}

#[allow(clippy::print_stdout)]
fn _saved(id: i64, scheduled: &str) {
    println!("Saved #{id} for {scheduled}");
}
