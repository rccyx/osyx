use crate::{
    remote::{Deletion, Remote},
    transfer::{self, Cancel, Execution, Plan, Progress},
};
use std::time::Instant;
use tokio::{sync::watch, task::JoinHandle};

pub(super) enum Outcome {
    Review(Plan),
    Delete(Deletion),
    Details(String),
    Message(String),
}

pub(super) struct Task {
    pub handle: JoinHandle<Result<(), transfer::Error>>,
    pub cancel: Cancel,
    pub progress: watch::Receiver<Progress>,
    pub started: Instant,
    pub queue: Vec<String>,
}

pub(super) struct Start {
    pub plan: Plan,
    pub overwrite: bool,
}

impl Task {
    pub fn start(remote: Remote, start: Start) -> Self {
        let Start { plan, overwrite } = start;
        let cancel = Cancel::new();
        let stop = cancel.clone();
        let queue = plan
            .files
            .iter()
            .map(|file| file.location.uri())
            .collect();
        let (progress, receiver) =
            watch::channel(Progress::default());
        let handle = tokio::spawn(async move {
            transfer::execute(
                &remote,
                Execution {
                    plan,
                    overwrite,
                    cancel: stop,
                    progress,
                },
            )
            .await
        });
        Self {
            handle,
            cancel,
            progress: receiver,
            started: Instant::now(),
            queue,
        }
    }
}
