use super::{
    Error,
    error::{NoWorkerSnafu, WorkerSnafu},
    files::{self, Control, Progress},
};
use crate::storage::bytes;
use snafu::OptionExt;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};

pub enum Job {
    Copy {
        requests: Vec<files::Request>,
        moving: bool,
    },
    Delete(Vec<files::DeleteRequest>),
}

#[derive(Clone, Copy)]
pub enum Operation {
    Copy,
    Move,
    Delete,
}

pub struct Work {
    pub operation: Operation,
    pub receiver: mpsc::Receiver<Progress>,
    _thread: Option<thread::JoinHandle<Result<usize, files::Error>>>,
    _cancel: Arc<AtomicBool>,
}

struct Feed {
    cancel: Arc<AtomicBool>,
    sender: mpsc::SyncSender<Progress>,
}

impl Operation {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Copy => "Copying",
            Self::Move => "Moving",
            Self::Delete => "Deleting",
        }
    }

    pub fn summary(self, count: usize) -> String {
        let verb = match self {
            Self::Copy => "Copied",
            Self::Move => "Moved",
            Self::Delete => "Deleted",
        };
        let noun = if count == 1 { "entry" } else { "entries" };
        format!("{verb} {count} {noun}")
    }

    pub fn progress(self, progress: &Progress) -> String {
        let quantity = match self {
            Self::Delete => {
                format!(
                    "{} / {} entries",
                    progress.done, progress.total
                )
            }
            Self::Copy | Self::Move => format!(
                "{} / {}",
                bytes(progress.done),
                bytes(progress.total)
            ),
        };
        format!("{}  {quantity}", progress.name)
    }
}

impl Work {
    pub fn start(job: Job) -> Self {
        let operation = match &job {
            Job::Copy { moving: true, .. } => Operation::Move,
            Job::Copy { .. } => Operation::Copy,
            Job::Delete(_) => Operation::Delete,
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        let (sender, receiver) = mpsc::sync_channel(32);
        let thread = thread::spawn(move || {
            _run(
                job,
                &Feed {
                    cancel: flag,
                    sender,
                },
            )
        });
        Self {
            operation,
            receiver,
            _thread: Some(thread),
            _cancel: cancel,
        }
    }

    pub fn is_finished(&self) -> bool {
        self._thread
            .as_ref()
            .is_none_or(thread::JoinHandle::is_finished)
    }

    pub fn finish(&mut self) -> Result<usize, Error> {
        let thread = self._thread.take().context(NoWorkerSnafu)?;
        let Ok(count) = thread.join() else {
            return WorkerSnafu.fail();
        };
        Ok(count?)
    }

    pub fn cancel(&self) {
        self._cancel.store(true, Ordering::Relaxed);
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        self.cancel();
        if let Some(thread) = self._thread.take() {
            let _joined = thread.join();
        }
    }
}

fn _run(job: Job, feed: &Feed) -> Result<usize, files::Error> {
    // a full channel drops the sample, the next one replaces it anyway
    let mut report = |progress| {
        let _sent = feed.sender.try_send(progress);
    };
    let mut control = Control {
        cancel: &feed.cancel,
        report: &mut report,
    };
    match job {
        Job::Copy { requests, .. } => _copy(&requests, &mut control),
        Job::Delete(requests) => {
            files::delete(&requests, &mut control)
        }
    }
}

fn _copy(
    requests: &[files::Request],
    control: &mut Control<'_>,
) -> Result<usize, files::Error> {
    let mut count = 0_usize;
    for request in requests {
        count = count.saturating_add(files::execute(
            request,
            Control {
                cancel: control.cancel,
                report: &mut *control.report,
            },
        )?);
    }
    Ok(count)
}
