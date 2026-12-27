use crate::remote::Remote;
use error::{CancelledSnafu, FailedSnafu, InterruptedSnafu};
use snafu::ensure;
use std::time::Instant;
use tokio::sync::watch;

pub use error::Error;
pub use plan::{Direction, Error as PlanError, File, Plan, Request};

mod download;
mod error;
mod plan;
mod upload;

#[derive(Clone)]
pub struct Cancel(watch::Sender<bool>);

#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub index: usize,
    pub count: usize,
    pub name: String,
    pub bytes: u64,
    pub total: u64,
    pub completed: usize,
    pub failed: usize,
    pub message: String,
    pub errors: Vec<String>,
}

pub struct Execution {
    pub plan: Plan,
    pub overwrite: bool,
    pub cancel: Cancel,
    pub progress: watch::Sender<Progress>,
}

pub struct Context<'a> {
    pub direction: Direction,
    pub file: &'a File,
    pub cancel: &'a Cancel,
    pub progress: &'a watch::Sender<Progress>,
    pub base: u64,
    pub overwrite: bool,
}

// one failed file doesn't stop the queue, every failure is reported at
// the end instead
pub async fn execute(
    remote: &Remote,
    execution: Execution,
) -> Result<(), Error> {
    let Execution {
        plan,
        overwrite,
        cancel,
        progress,
    } = execution;
    let mut state = Progress {
        count: plan.files.len(),
        total: _total(&plan, overwrite),
        ..Progress::default()
    };
    for (index, file) in plan.files.iter().enumerate() {
        ensure!(!cancel.stopped(), CancelledSnafu);
        let skipped = file.exists && !overwrite;
        state.index = index;
        state.name = file.location.uri();
        state.message =
            if skipped { "skipped" } else { "running" }.into();
        progress.send_replace(state.clone());
        if skipped && !file.directory {
            continue;
        }
        let context = Context {
            direction: plan.direction,
            file,
            cancel: &cancel,
            progress: &progress,
            base: state.bytes,
            overwrite,
        };
        let moved =
            context._run(remote).await.map(|()| file.bytes).map_err(
                |error| {
                    let uri = file.location.uri();
                    format!("{uri}: {}", tui::error_chain(&error))
                },
            );
        state._settle(moved);
        progress.send_replace(state.clone());
        ensure!(
            !cancel.stopped(),
            InterruptedSnafu {
                message: &state.message
            }
        );
    }
    ensure!(
        state.failed == 0,
        FailedSnafu {
            count: state.failed,
            errors: state.errors.clone()
        }
    );
    Ok(())
}

pub fn human(bytes: u64) -> String {
    let units = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut divisor = 1_u64;
    let mut unit = "B";
    for next in units {
        unit = next;
        if bytes.checked_div(divisor).unwrap_or(0) < 1024
            || next == "TiB"
        {
            break;
        }
        divisor = divisor.saturating_mul(1024);
    }
    format!(
        "{}.{} {unit}",
        bytes.checked_div(divisor).unwrap_or(0),
        bytes
            .checked_rem(divisor)
            .unwrap_or(0)
            .saturating_mul(10)
            .checked_div(divisor)
            .unwrap_or(0)
    )
}

pub fn rate(progress: &Progress, started: Instant) -> String {
    let seconds = started.elapsed().as_secs().max(1);
    let speed = progress.bytes.checked_div(seconds).unwrap_or(0);
    let remaining = progress
        .total
        .saturating_sub(progress.bytes)
        .checked_div(speed);
    format!(
        "{}/{} · {}/s · ETA {}",
        human(progress.bytes),
        human(progress.total),
        human(speed),
        remaining.map_or_else(
            || "…".into(),
            |seconds| format!("{}m {}s", seconds / 60, seconds % 60)
        )
    )
}

impl Cancel {
    pub fn new() -> Self {
        Self(watch::channel(false).0)
    }

    pub fn stop(&self) {
        self.0.send_replace(true);
    }

    pub fn stopped(&self) -> bool {
        *self.0.borrow()
    }

    pub async fn cancelled(&self) {
        let mut receiver = self.0.subscribe();
        // the sender lives in self, so the channel can't close under us
        let _closed = receiver.wait_for(|stopped| *stopped).await;
    }
}

impl Context<'_> {
    pub fn advance(&self, bytes: u64) {
        self.progress.send_modify(|progress| {
            progress.bytes = self.base.saturating_add(bytes);
        });
    }

    async fn _run(&self, remote: &Remote) -> Result<(), Error> {
        match self.direction {
            Direction::Upload => Ok(upload::run(remote, self).await?),
            Direction::Download => download::run(remote, self).await,
        }
    }
}

impl Progress {
    fn _settle(&mut self, moved: Result<u64, String>) {
        match moved {
            Ok(bytes) => {
                self.completed = self.completed.saturating_add(1);
                self.bytes = self.bytes.saturating_add(bytes);
            }
            Err(message) => {
                self.failed = self.failed.saturating_add(1);
                self.errors.push(message.clone());
                self.message = message;
            }
        }
    }
}

// skipped files don't count toward the bytes left to move
fn _total(plan: &Plan, overwrite: bool) -> u64 {
    plan.files
        .iter()
        .filter(|file| overwrite || !file.exists || file.directory)
        .map(|file| file.bytes)
        .sum()
}
