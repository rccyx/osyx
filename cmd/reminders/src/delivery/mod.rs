use crate::{
    clock,
    queue::{Delivery, Queue, Receipt, Reminder},
};
use error::{
    HeldSnafu, RetrySnafu, RunSnafu, SendSnafu, SpawnSnafu,
    WorkerSnafu,
};
use snafu::{IntoError, OptionExt, ResultExt, ensure};
use std::{
    process::{Command, Stdio},
    slice,
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread,
    time::Duration,
};

pub use error::Error;

mod error;

const RETRY: i64 = 15_000;
const TICK: Duration = Duration::from_secs(1);

// the service keeps running after a failed alert, which is retried
// later, and reports it on stderr
pub fn run(queue: &mut Queue) -> Result<(), Error> {
    let _lock = queue.service_lock()?.context(HeldSnafu)?;
    loop {
        if let Some(error) = _deliver(queue)? {
            eprintln!(
                "reminders: {}",
                tui::escape_control(&tui::error_chain(&error))
            );
        }
        thread::sleep(TICK);
    }
}

/// Delivers reminders in the background while the agenda is open,
/// handing each failure to the agenda through the receiver.
pub fn while_open<E: From<Error>>(
    agenda: impl FnOnce(&Receiver<Error>) -> Result<(), E>,
) -> Result<(), E> {
    thread::scope(|scope| {
        let (stop, stopped) = mpsc::channel();
        let (report, reports) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("reminder-delivery".to_owned())
            .spawn_scoped(scope, move || _worker(&stopped, &report))
            .context(SpawnSnafu)?;
        let shown = agenda(&reports);
        drop(stop);
        worker.join().map_err(|_| WorkerSnafu.build())?;
        shown
    })
}

// a closed report channel means the agenda is gone, so there's no one
// left to tell
fn _worker(stopped: &Receiver<()>, report: &Sender<Error>) {
    let send = |error| report.send(error).is_ok();
    if let Err(error) = _desktop(stopped, send) {
        drop(report.send(error));
    }
}

// only the process holding the service lock delivers, so an open
// agenda and a running service never alert twice
fn _desktop(
    stopped: &Receiver<()>,
    report: impl Fn(Error) -> bool,
) -> Result<(), Error> {
    let mut queue = Queue::open()?;
    loop {
        if let Some(_lock) = queue.service_lock()?
            && let Some(error) = _deliver(&mut queue)?
            && !report(error)
        {
            return Ok(());
        }
        if stopped.recv_timeout(TICK)
            != Err(RecvTimeoutError::Timeout)
        {
            return Ok(());
        }
    }
}

// a failed alert isn't fatal, so it comes back as a value after the
// retry time is recorded
fn _deliver(queue: &mut Queue) -> Result<Option<Error>, Error> {
    let due = queue.due(clock::now()?)?;
    let Some(reminder) = due.first() else {
        return Ok(None);
    };
    let sent = _send(reminder);
    let outcome = match sent {
        Ok(()) => Delivery::Sent(clock::now()?),
        Err(_) => {
            Delivery::Retry(clock::now()?.saturating_add(RETRY))
        }
    };
    queue.record_delivery(Receipt {
        batch: slice::from_ref(reminder),
        outcome,
    })?;
    Ok(sent.err().map(|error| RetrySnafu.into_error(error)))
}

fn _send(reminder: &Reminder) -> Result<(), Error> {
    let title =
        format!("reminder · {}", clock::hour_minute(reminder.due)?);
    let body = reminder
        .message
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let output = Command::new("timeout")
        .args([
            "--kill-after=1s",
            "5s",
            "notify-send",
            "--app-name=reminders",
            "--urgency=critical",
            "--expire-time=0",
            "--category=reminder",
            "--",
            &title,
            &body,
        ])
        .stdin(Stdio::null())
        .output()
        .context(RunSnafu)?;
    ensure!(
        output.status.success(),
        SendSnafu {
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).trim(),
        }
    );
    Ok(())
}
