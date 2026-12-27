use super::error::{Error, WorkerSnafu};
use crate::transfer::{Plan, Progress};
use std::{
    sync::mpsc::{self, Receiver},
    thread::{self, JoinHandle},
};

pub(super) struct Task {
    pub progress: Receiver<Progress>,
    _thread: Option<JoinHandle<Result<usize, Error>>>,
}

impl Task {
    pub fn start(plan: Plan) -> Self {
        let (sender, progress) = mpsc::channel();
        // a closed receiver only means nobody watches the progress
        let send = move |state| drop(sender.send(state));
        let thread = thread::spawn(move || Ok(plan.execute(send)?));
        Self {
            progress,
            _thread: Some(thread),
        }
    }

    pub fn finish(&mut self) -> Option<Result<usize, Error>> {
        let thread =
            self._thread.take_if(|thread| thread.is_finished())?;
        Some(thread.join().unwrap_or_else(|_| WorkerSnafu.fail()))
    }
}

impl Drop for Task {
    fn drop(&mut self) {
        if let Some(thread) = self._thread.take() {
            let _joined = thread.join();
        }
    }
}
