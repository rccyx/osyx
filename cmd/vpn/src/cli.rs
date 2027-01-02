use crate::{
    app::{self, Addition, Outcome},
    profile::{InvalidName, Name, Rename, Source},
    screen,
    tunnel::{self, RootAction},
};
use clap::{Parser, Subcommand};
use snafu::{Report, ResultExt, Snafu, ensure};
use std::{
    env,
    io::{self, IsTerminal, Write},
    path::PathBuf,
    process::{Command, ExitCode, Termination},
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
        "the vault isn't initialized, run secrets init"
    ))]
    NeedInit,

    #[snafu(display("the vault wasn't initialized"))]
    Declined,

    #[snafu(display("can't start secrets init"))]
    Secrets { source: io::Error },

    #[snafu(display("secrets init failed"))]
    InitFailed,

    #[snafu(display("can't read the answer"))]
    Answer { source: io::Error },

    #[snafu(display("can't write to stdout"))]
    Output { source: io::Error },
}

pub fn run() -> ExitCode {
    match Args::parse().action {
        None => Report::capture(|| {
            _ready()?;
            Ok::<_, Error>(screen::run()?)
        })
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
    if !matches!(command, ProfileCommand::Init { .. }) {
        _ready()?;
    }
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
    _ready()?;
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

fn _ready() -> Result<(), Error> {
    if app::profiles()?.is_some() {
        return Ok(());
    }
    ensure!(io::stdin().is_terminal(), NeedInitSnafu);
    ensure!(_agreed()?, DeclinedSnafu);
    let status = Command::new(_secrets())
        .arg("init")
        .status()
        .context(SecretsSnafu)?;
    ensure!(status.success(), InitFailedSnafu);
    Ok(())
}

fn _agreed() -> Result<bool, Error> {
    let mut stdout = io::stdout();
    write!(stdout, "Initialize the vault? [y/N] ")
        .and_then(|()| stdout.flush())
        .context(OutputSnafu)?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer).context(AnswerSnafu)?;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

fn _secrets() -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|dir| dir.join("secrets")))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| PathBuf::from("secrets"))
}

fn _list() -> Result<(), Error> {
    let names = app::profiles()?.ok_or(Error::NeedInit)?;
    let mut stdout = io::stdout().lock();
    for name in names {
        writeln!(stdout, "{name}").context(OutputSnafu)?;
    }
    Ok(())
}

fn _report(outcome: &Outcome) -> Result<(), Error> {
    writeln!(io::stdout(), "vpn: {outcome}").context(OutputSnafu)
}
