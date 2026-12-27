use crate::{
    finger::Finger,
    reader::{Operation, Outcome, Progress, Task},
};
use error::{
    AuthenticateSnafu, ExecutableSnafu, FailedSnafu, PipeSnafu,
    ReadSnafu, SilentSnafu, SpawnSnafu, SudoSnafu, WaitSnafu,
    WireSnafu,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    env,
    io::{BufRead, BufReader, Read},
    process::{Child, ChildStdout, Command, Stdio},
    sync::mpsc::Sender,
    thread,
};
use wire::Line;
use zbus::OwnedObjectPath;

pub use error::Error;
pub use root::{Root, serve};

mod error;
mod root;
mod wire;

#[cfg(test)]
#[path = "../../tests/unit/wire.rs"]
mod tests;

struct Call<'a> {
    task: &'a Task,
    path: &'a OwnedObjectPath,
    scan: &'static str,
}

// fprintd only enrolls and deletes for root without a polkit prompt,
// listing and verifying work as the user
pub const fn required(task: &Task) -> bool {
    match task {
        Task::Enroll(_) | Task::Remove(_) => true,
        Task::Verify(_) => false,
    }
}

pub fn authenticate() -> Result<(), Error> {
    let status =
        Command::new("sudo").arg("-v").status().context(SudoSnafu)?;
    ensure!(status.success(), AuthenticateSnafu { status });
    Ok(())
}

// sudo -n fails instead of prompting, so this only passes while the
// credential is cached and no terminal is needed
pub fn authenticated() -> bool {
    Command::new("sudo")
        .args(["-n", "-v"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

pub fn execute(operation: Operation) -> Result<Outcome, Error> {
    let Operation {
        task,
        path,
        scan,
        progress,
        cancel,
        ..
    } = operation;
    let mut child = _spawn(&Call {
        task: &task,
        path: &path,
        scan: wire::scan(scan),
    })?;
    let stdin =
        child.stdin.take().context(PipeSnafu { stream: "stdin" })?;
    let stdout = child
        .stdout
        .take()
        .context(PipeSnafu { stream: "stdout" })?;
    let mut stderr = child
        .stderr
        .take()
        .context(PipeSnafu { stream: "stderr" })?;
    // closing the child's stdin is the cancel signal
    thread::spawn(move || {
        let _cancelled = cancel.blocking_recv();
        drop(stdin);
    });
    let outcome = _relay(stdout, &progress)?;
    let mut message = String::new();
    stderr.read_to_string(&mut message).context(ReadSnafu)?;
    let status = child.wait().context(WaitSnafu)?;
    ensure!(
        status.success(),
        FailedSnafu {
            status,
            stderr: message.trim().trim_start_matches("fp: "),
        }
    );
    outcome.context(SilentSnafu)
}

fn _spawn(call: &Call<'_>) -> Result<Child, Error> {
    _command(call)?
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context(SpawnSnafu)
}

fn _relay(
    stdout: ChildStdout,
    progress: &Sender<Progress>,
) -> Result<Option<Outcome>, Error> {
    let mut outcome = None;
    for line in BufReader::new(stdout).lines() {
        let line = line.context(ReadSnafu)?;
        match wire::decode(&line).context(WireSnafu { line })? {
            // a closed channel means the TUI is gone, the child still
            // finishes so the reader gets released
            Line::Progress(update) => drop(progress.send(update)),
            Line::Outcome(done) => outcome = Some(done),
        }
    }
    Ok(outcome)
}

fn _command(call: &Call<'_>) -> Result<Command, Error> {
    let Call { task, path, scan } = *call;
    let executable = env::current_exe().context(ExecutableSnafu)?;
    let mut command = Command::new("sudo");
    // -n: the TUI authenticates up front, a prompt here would hang
    command.args(["-n", "--"]).arg(executable).arg("__root");
    match task {
        Task::Enroll(fingers) => {
            command.args(["enroll", path.as_str(), scan]);
            command
                .args(fingers.iter().map(|finger| finger.bus_name()));
        }
        Task::Verify(finger) => {
            command.args(["verify", path.as_str(), scan]);
            command.args(finger.map(Finger::bus_name));
        }
        Task::Remove(finger) => {
            command.args(["remove", path.as_str(), scan]);
            command.arg(finger.bus_name());
        }
    }
    Ok(command)
}
