use crate::{
    remote::{Connection, Entry, Listing, Location, Remote, Target},
    transfer::{self, Cancel, Execution, Plan, Progress, Request},
    tui,
};
use args::{Action, Args};
use clap::Parser;
use error::{
    DeclinedSnafu, KeptSnafu, SignalSnafu, StderrSnafu, StdoutSnafu,
    WorkerSnafu,
};
use snafu::{ResultExt, ensure};
use std::{
    io::{self, Write},
    time::{Duration, Instant},
};
use tokio::{sync::watch, task::JoinHandle};

pub use error::Error;

mod args;
mod error;
mod prompt;

struct Watch {
    _task: JoinHandle<Result<(), transfer::Error>>,
    _cancel: Cancel,
    _progress: watch::Receiver<Progress>,
}

pub async fn run() -> Result<(), Error> {
    let args = Args::parse();
    let endpoint = args
        .endpoint
        .or_else(|| std::env::var("AWS_ENDPOINT_URL").ok());
    let remote = Remote::connect(Connection {
        profile: args.profile,
        region: args.region,
        endpoint,
    })
    .await;
    let Some(action) = args.command else {
        return Ok(tui::run(remote, args.bucket).await?);
    };
    _act(&remote, action).await
}

async fn _act(remote: &Remote, action: Action) -> Result<(), Error> {
    match action {
        Action::Upload {
            sources,
            destination,
        } => {
            let destination = Location::parse(&destination)?;
            let request = Request::Upload {
                sources,
                destination,
            };
            _transfer(remote, request).await
        }
        Action::Download {
            sources,
            destination,
        } => {
            let request = Request::Download {
                sources: _locations(&sources)?,
                destination,
            };
            _transfer(remote, request).await
        }
        Action::Ls { location } => _list(remote, location).await,
        Action::Info { location } => _info(remote, &location).await,
        Action::Mkdir { location } => {
            Ok(remote.mkdir(&Location::parse(&location)?).await?)
        }
        Action::Create { name } => {
            remote.create_bucket(&name).await?;
            _say(&format!("Created {name}"))
        }
        Action::Delete { name } => {
            _delete(remote, Target::Bucket(name)).await
        }
        Action::Rm { locations } => {
            let target = Target::Objects(_locations(&locations)?);
            _delete(remote, target).await
        }
    }
}

fn _locations(texts: &[String]) -> Result<Vec<Location>, Error> {
    Ok(texts
        .iter()
        .map(|text| Location::parse(text))
        .collect::<Result<_, _>>()?)
}

async fn _list(
    remote: &Remote,
    text: Option<String>,
) -> Result<(), Error> {
    let location = text
        .map(|text| Location::parse(&text))
        .transpose()?
        .unwrap_or_default();
    let mut token = None;
    loop {
        let listing = Listing {
            location: &location,
            token,
        };
        let page = remote.page(listing).await?;
        for entry in &page.entries {
            _say(&_row(entry))?;
        }
        token = page.next;
        if token.is_none() {
            return Ok(());
        }
    }
}

// a bare bucket shows its public access settings, an object its metadata
async fn _info(remote: &Remote, text: &str) -> Result<(), Error> {
    let location = Location::parse(text)?;
    let details = if location.key.is_empty() {
        remote.access(&location.bucket).await?
    } else {
        remote.details(&location).await?
    };
    _say(&details)
}

async fn _delete(
    remote: &Remote,
    target: Target,
) -> Result<(), Error> {
    let plan = remote.plan_delete(target).await?;
    _say(&plan.summary())?;
    ensure!(
        prompt::answer("Confirmation: ")? == plan.confirmation,
        KeptSnafu
    );
    remote.delete(&plan).await?;
    _say("Deletion complete")
}

async fn _transfer(
    remote: &Remote,
    request: Request,
) -> Result<(), Error> {
    let plan = Plan::prepare(remote, request).await?;
    _say(&plan.summary())?;
    let overwrite = _overwrite(&plan)?;
    ensure!(
        prompt::answer("Start transfer? [y/N]: ")?
            .eq_ignore_ascii_case("y"),
        DeclinedSnafu
    );
    let cancel = Cancel::new();
    let (sender, receiver) = watch::channel(Progress::default());
    let execution = Execution {
        plan,
        overwrite,
        cancel: cancel.clone(),
        progress: sender,
    };
    let owned = remote.clone();
    let task = tokio::spawn(async move {
        transfer::execute(&owned, execution).await
    });
    _watch(Watch {
        _task: task,
        _cancel: cancel,
        _progress: receiver,
    })
    .await
}

fn _overwrite(plan: &Plan) -> Result<bool, Error> {
    if plan.collisions() == 0 {
        return Ok(false);
    }
    let prompt = "Existing files: [o]verwrite, [s]kip, [c]ancel: ";
    match prompt::answer(prompt)?.as_str() {
        "o" => Ok(true),
        "s" => Ok(false),
        _ => DeclinedSnafu.fail(),
    }
}

// Ctrl+C cancels the queue and waits for its cleanup instead of exiting
async fn _watch(watch: Watch) -> Result<(), Error> {
    let Watch {
        _task: mut task,
        _cancel: cancel,
        _progress: progress,
    } = watch;
    let started = Instant::now();
    let mut timer = tokio::time::interval(Duration::from_millis(200));
    loop {
        tokio::select! {
            finished = &mut task => {
                writeln!(io::stderr()).context(StderrSnafu)?;
                finished.context(WorkerSnafu)??;
                return _say("Transfer complete");
            }
            signal = tokio::signal::ctrl_c() => {
                signal.context(SignalSnafu)?;
                cancel.stop();
            }
            _ = timer.tick() => _report(&progress.borrow(), started)?,
        }
    }
}

fn _report(
    progress: &Progress,
    started: Instant,
) -> Result<(), Error> {
    let mut stderr = io::stderr();
    write!(
        stderr,
        "\r\x1b[2K{}/{} {} {}",
        progress.index.saturating_add(1),
        progress.count,
        transfer::rate(progress, started),
        ::tui::escape_control(&progress.name)
    )
    .context(StderrSnafu)?;
    stderr.flush().context(StderrSnafu)
}

fn _row(entry: &Entry) -> String {
    let size = if entry.directory {
        "DIR".into()
    } else {
        entry.size.to_string()
    };
    format!("{}\t{size}\t{}", entry.key, entry.modified)
}

fn _say(text: &str) -> Result<(), Error> {
    writeln!(io::stdout(), "{text}").context(StdoutSnafu)
}
