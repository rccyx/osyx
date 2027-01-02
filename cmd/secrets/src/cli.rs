use crate::{
    error::{
        AnswerSnafu, LocationSnafu, PrintSnafu, PushSnafu, Result,
    },
    init,
    migrate::{self, Push, Request},
    signals::Signals,
};
use clap::{Parser, Subcommand};
use snafu::{OptionExt, ResultExt};
use std::{
    env,
    io::{self, Write},
    path::PathBuf,
};

#[derive(Parser)]
#[command(name = "secrets", version, about)]
struct Args {
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    #[command(
        about = "Create the vault, a key if needed, and its Git repository"
    )]
    Init {
        #[arg(long, help = "Full fingerprint of the key to use")]
        recipient: Option<String>,
    },
    #[command(
        about = "Move every secret and its whole history to another GPG key"
    )]
    Migrate {
        #[arg(help = "Full fingerprint of the new key")]
        key: String,
        #[arg(long, help = "Push without asking")]
        yes: bool,
    },
}

const SECRETS: &str = "yx-secrets";

pub fn run() -> Result<()> {
    match Args::parse().command {
        Action::Init { recipient } => {
            init::run(&_directory()?, recipient.as_deref())
        }
        Action::Migrate { key, yes } => _migrate(&key, yes),
    }
}

fn _migrate(key: &str, yes: bool) -> Result<()> {
    let root = _directory()?;
    let signals = Signals::hold()?;
    let moved = migrate::run(
        Request {
            root: &root,
            key,
        },
        &signals,
    )?;
    let mut stdout = io::stdout();
    writeln!(
        stdout,
        "Moved {} commits and {} files to {}.\nThe old history is in {}.",
        moved.commits, moved.files, moved.key, moved.old_branch
    )
    .context(PrintSnafu)?;
    let Some(push) = moved.push()? else {
        return Ok(());
    };
    writeln!(
        stdout,
        "\n{} still has the old key. This changes that:\n  {}\n  {}",
        push.remote(),
        push.old_command(),
        push.new_command()
    )
    .context(PrintSnafu)?;
    drop(signals);
    if !yes && !_agreed(&mut stdout)? {
        return writeln!(stdout, "Nothing was pushed.")
            .context(PrintSnafu);
    }
    _push(&push)?;
    writeln!(stdout, "Pushed.").context(PrintSnafu)
}

fn _push(push: &Push) -> Result<()> {
    push.old().context(PushSnafu)?;
    push.current().context(PushSnafu)
}

fn _agreed(stdout: &mut impl Write) -> Result<bool> {
    write!(stdout, "Push now? [y/N] ")
        .and_then(|()| stdout.flush())
        .context(PrintSnafu)?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer).context(AnswerSnafu)?;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

fn _directory() -> Result<PathBuf> {
    let data = _absolute("XDG_DATA_HOME")
        .or_else(|| {
            _absolute("HOME")
                .map(|home| home.join(".local").join("share"))
        })
        .context(LocationSnafu)?;
    Ok(data.join(SECRETS))
}

fn _absolute(variable: &str) -> Option<PathBuf> {
    env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}
