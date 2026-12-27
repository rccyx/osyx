mod error;

use crate::{
    model::{Action, Snapshot, Target},
    server::Server,
    tui,
};
use clap::{Parser, Subcommand};
use error::{NotFoundSnafu, PrintSnafu};
use snafu::{OptionExt, ResultExt};
use std::io::{self, Write};

pub use error::Error;

#[derive(Parser)]
#[command(
    name = "audio",
    about = "Live audio mixer, no command opens the TUI"
)]
struct Args {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    Status,
    Restart,
    List,
    Output {
        id: u32,
        #[arg(long)]
        move_streams: bool,
    },
    Input {
        id: u32,
        #[arg(long)]
        move_streams: bool,
    },
    Volume {
        target: Target,
        #[arg(value_parser = clap::value_parser!(u32).range(0..=150))]
        percent: u32,
    },
    Mute {
        target: Target,
    },
    Move {
        stream: Target,
        device: u32,
    },
}

pub fn run() -> Result<(), Error> {
    let Some(command) = Args::parse().command else {
        return Ok(tui::run()?);
    };
    let mut server = Server::connect()?;
    let snapshot = server.snapshot()?;
    let action = match command {
        Command::Restart => Action::Restart,
        Command::Status => return _status(&snapshot),
        Command::List => return _list(&snapshot),
        Command::Output { id, move_streams } => Action::Default {
            target: Target::Output(id),
            move_streams,
        },
        Command::Input { id, move_streams } => Action::Default {
            target: Target::Input(id),
            move_streams,
        },
        Command::Volume { target, percent } => {
            Action::Volume(target, percent)
        }
        Command::Mute { target } => {
            let controls =
                snapshot.controls(target).context(NotFoundSnafu)?;
            Action::Mute(target, !controls.muted)
        }
        Command::Move { stream, device } => {
            Action::Move { stream, device }
        }
    };
    let message = server.execute(action)?;
    writeln!(io::stdout(), "{message}").context(PrintSnafu)
}

fn _status(snapshot: &Snapshot) -> Result<(), Error> {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{}", snapshot.server).context(PrintSnafu)?;
    for (label, devices) in
        [("Output", &snapshot.outputs), ("Input", &snapshot.inputs)]
    {
        let device = devices.iter().find(|device| device.default);
        writeln!(
            stdout,
            "{label}: {}",
            device.map_or("none", |device| device
                .controls
                .label
                .as_str())
        )
        .context(PrintSnafu)?;
    }
    let playback = snapshot
        .applications
        .iter()
        .filter(|app| app.controls.target.is_output())
        .count();
    writeln!(
        stdout,
        "Streams: {playback} playback, {} capture",
        snapshot.applications.len().saturating_sub(playback)
    )
    .context(PrintSnafu)?;
    Ok(())
}

fn _list(snapshot: &Snapshot) -> Result<(), Error> {
    let mut stdout = io::stdout().lock();
    for device in snapshot.outputs.iter().chain(&snapshot.inputs) {
        writeln!(
            stdout,
            "{}{}  {}  {}%{}",
            device.controls.target,
            if device.default { " *" } else { "" },
            device.controls.label,
            device.controls.volume.unwrap_or(0),
            if device.controls.muted { " muted" } else { "" }
        )
        .context(PrintSnafu)?;
    }
    for app in &snapshot.applications {
        writeln!(
            stdout,
            "{}  {}  {}  → {}{}",
            app.controls.target,
            app.controls.label,
            app.controls.volume.map_or_else(
                || "volume unavailable".into(),
                |percent| format!("{percent}%")
            ),
            snapshot.destination(app),
            if app.controls.muted { " muted" } else { "" }
        )
        .context(PrintSnafu)?;
    }
    Ok(())
}
