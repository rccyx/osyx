use super::{
    error::{
        Error, FingerSnafu, PanickedSnafu, PathSnafu, RuntimeSnafu,
        ScanSnafu, SendSnafu, SudoUserSnafu,
    },
    wire,
};
use crate::{
    finger::Finger,
    reader::{self, Operation, Progress, Scan, Task},
};
use clap::{Args, Subcommand};
use snafu::{OptionExt, ResultExt};
use std::{
    env,
    io::{self, Write},
    sync::mpsc::{self, Receiver},
    thread,
};
use tokio::sync::oneshot;
use zbus::OwnedObjectPath;

// what the TUI asks root to do. every argument is checked again here,
// root trusts nothing it didn't parse itself
#[derive(Subcommand)]
pub enum Root {
    Enroll {
        #[command(flatten)]
        target: Target,
        #[arg(required = true)]
        fingers: Vec<String>,
    },
    Verify {
        #[command(flatten)]
        target: Target,
        finger: Option<String>,
    },
    Remove {
        #[command(flatten)]
        target: Target,
        finger: String,
    },
}

#[derive(Args)]
pub struct Target {
    reader: String,
    scan: String,
}

struct Request {
    task: Task,
    path: OwnedObjectPath,
    scan: Scan,
}

pub fn serve(root: Root) -> Result<(), Error> {
    // fprintd manages the prints of the person who ran sudo, never root's
    let user = env::var("SUDO_USER")
        .ok()
        .filter(|user| !user.is_empty())
        .context(SudoUserSnafu)?;
    let Request { task, path, scan } = _parse(root)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context(RuntimeSnafu)?;
    let (progress, updates) = mpsc::channel();
    let (stop, cancel) = oneshot::channel();
    // the TUI closes stdin to cancel, and a TUI that died closes it too
    thread::spawn(move || {
        let _drained = io::copy(&mut io::stdin(), &mut io::sink());
        let _sent = stop.send(());
    });
    let writer = thread::spawn(move || _stream(&updates));
    let outcome = runtime.block_on(reader::execute(Operation {
        task,
        path,
        scan,
        user: Some(user),
        progress,
        cancel,
    }));
    writer.join().map_err(|_| PanickedSnafu.build())??;
    _send(&wire::outcome(&outcome?))
}

fn _parse(root: Root) -> Result<Request, Error> {
    match root {
        Root::Enroll { target, fingers } => {
            let fingers = fingers
                .iter()
                .map(|name| _finger(name))
                .collect::<Result<_, _>>()?;
            _request(target, Task::Enroll(fingers))
        }
        Root::Verify { target, finger } => {
            let finger =
                finger.as_deref().map(_finger).transpose()?;
            _request(target, Task::Verify(finger))
        }
        Root::Remove { target, finger } => {
            _request(target, Task::Remove(_finger(&finger)?))
        }
    }
}

fn _request(target: Target, task: Task) -> Result<Request, Error> {
    let Target { reader, scan } = target;
    Ok(Request {
        task,
        scan: wire::parse_scan(&scan)
            .context(ScanSnafu { token: scan })?,
        path: OwnedObjectPath::try_from(reader.as_str())
            .context(PathSnafu { path: reader })?,
    })
}

fn _finger(name: &str) -> Result<Finger, Error> {
    Finger::from_bus(name).context(FingerSnafu { name })
}

fn _stream(updates: &Receiver<Progress>) -> Result<(), Error> {
    for update in updates {
        _send(&wire::progress(&update))?;
    }
    Ok(())
}

fn _send(line: &str) -> Result<(), Error> {
    writeln!(io::stdout(), "{line}").context(SendSnafu)
}
