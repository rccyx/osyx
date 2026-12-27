use crate::{
    app::{self, Addition, Outcome},
    profile::{InvalidName, Name, Rename, Source},
    screen,
    tunnel::{self, RootAction},
};
use clap::{Parser, Subcommand};
use snafu::{Report, ResultExt, Snafu};
use std::{
    io::{self, Write},
    path::PathBuf,
    process::{ExitCode, Termination},
};

#[derive(Parser)]
#[command(name = "vpn", about = "Encrypted WireGuard profiles")]
struct Args {
    #[command(subcommand)]
    action: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    #[command(flatten)]
    Profile(ProfileCommand),

    #[command(flatten)]
    Tunnel(TunnelCommand),

    #[command(name = "__root", hide = true)]
    Root {
        #[command(subcommand)]
        action: RootAction,
    },
}

#[derive(Subcommand)]
enum ProfileCommand {
    /// Create the encrypted store for a GPG secret key
    Init {
        #[arg(long)]
        recipient: String,
    },
    /// Add a profile from a file, or paste it on stdin
    Add {
        name: String,
        #[arg(long)]
        file: Option<PathBuf>,
    },
    /// Rename a disconnected profile
    Rename { from: String, to: String },
    /// Delete a disconnected profile
    Remove { name: String },
    /// List saved profiles
    List,
}

#[derive(Subcommand)]
enum TunnelCommand {
    /// Connect to a profile, or switch to it
    On { name: String },
    /// Disconnect the active profile
    Off,
    /// Show the interface, handshakes and traffic
    Status,
}

#[derive(Debug, Snafu)]
enum Error {
    #[snafu(transparent)]
    App { source: app::Error },

    #[snafu(transparent)]
    Screen { source: screen::Error },

    #[snafu(transparent)]
    Name { source: InvalidName },

    #[snafu(display(
        "profile store isn't initialized, run vpn init --recipient FINGERPRINT"
    ))]
    Uninitialized,

    #[snafu(display("can't write to stdout"))]
    Output { source: io::Error },
}

pub fn run() -> ExitCode {
    match Args::parse().action {
        None => Report::capture(|| Ok::<_, Error>(screen::run()?))
            .report(),
        Some(Action::Profile(command)) => {
            Report::capture(|| _profile(command)).report()
        }
        Some(Action::Tunnel(command)) => {
            Report::capture(|| _tunnel(command)).report()
        }
        Some(Action::Root { action }) => tunnel::serve(action),
    }
}

fn _profile(command: ProfileCommand) -> Result<(), Error> {
    let outcome = match command {
        ProfileCommand::Init { recipient } => {
            app::initialize(&recipient)?
        }
        ProfileCommand::Add { name, file } => app::add(Addition {
            name: Name::parse(&name)?,
            source: file.map_or(Source::Stdin, Source::File),
        })?,
        ProfileCommand::Rename { from, to } => {
            let rename = Rename {
                from: Name::parse(&from)?,
                to: Name::parse(&to)?,
            };
            app::authenticate()?;
            app::rename(rename)?
        }
        ProfileCommand::Remove { name } => {
            let name = Name::parse(&name)?;
            app::authenticate()?;
            app::remove(name)?
        }
        ProfileCommand::List => return _list(),
    };
    _report(&outcome)
}

fn _tunnel(command: TunnelCommand) -> Result<(), Error> {
    let outcome = match command {
        TunnelCommand::On { name } => {
            let name = Name::parse(&name)?;
            app::authenticate()?;
            app::connect(app::prepare(name)?)?
        }
        TunnelCommand::Off => {
            app::authenticate()?;
            app::disconnect()?
        }
        TunnelCommand::Status => {
            app::authenticate()?;
            let status = screen::describe_status(&app::status()?);
            return writeln!(io::stdout(), "{status}")
                .context(OutputSnafu);
        }
    };
    _report(&outcome)
}

fn _list() -> Result<(), Error> {
    let names = app::profiles()?.ok_or(Error::Uninitialized)?;
    let mut stdout = io::stdout().lock();
    for name in names {
        writeln!(stdout, "{name}").context(OutputSnafu)?;
    }
    Ok(())
}

fn _report(outcome: &Outcome) -> Result<(), Error> {
    writeln!(io::stdout(), "vpn: {outcome}").context(OutputSnafu)
}
