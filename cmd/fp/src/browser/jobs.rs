use super::error::{Error, RuntimeSnafu, WorkerSnafu};
use crate::{
    privilege,
    reader::{self, Operation, Outcome, Progress, Reader, Task},
};
use snafu::ResultExt;
use std::{
    sync::mpsc::{self, Receiver, Sender, TryRecvError},
    thread,
};
use tokio::{runtime::Runtime, sync::oneshot};

pub(super) struct Request {
    _path: zbus::OwnedObjectPath,
    _scan: reader::Scan,
    _task: Task,
}

pub(super) struct Running {
    pub progress: Receiver<Progress>,
    _report: Receiver<Result<Report, Error>>,
    _cancel: Option<oneshot::Sender<()>>,
}

pub(super) struct Report {
    pub readers: Result<Vec<Reader>, reader::Error>,
    pub outcome: Option<Result<Outcome, Error>>,
}

struct Channels {
    progress: Sender<Progress>,
    cancel: oneshot::Receiver<()>,
}

impl Request {
    pub(super) fn new(reader: &Reader, task: Task) -> Self {
        Self {
            _path: reader.path.clone(),
            _scan: reader.scan,
            _task: task,
        }
    }

    pub(super) const fn privileged(&self) -> bool {
        privilege::required(&self._task)
    }

    fn _operation(self, channels: Channels) -> Operation {
        let Channels { progress, cancel } = channels;
        Operation {
            task: self._task,
            path: self._path,
            scan: self._scan,
            user: None,
            progress,
            cancel,
        }
    }
}

impl Running {
    pub(super) fn start(request: Option<Request>) -> Self {
        let (send, report) = mpsc::channel();
        let (progress_send, progress) = mpsc::channel();
        let (stop, cancel) = oneshot::channel();
        thread::spawn(move || {
            let channels = Channels {
                progress: progress_send,
                cancel,
            };
            // the UI drops the receiver only when it's exiting
            let _sent = send.send(_run(request, channels));
        });
        Self {
            progress,
            _report: report,
            _cancel: Some(stop),
        }
    }

    pub(super) fn poll(
        &self,
    ) -> Result<Option<Result<Report, Error>>, Error> {
        match self._report.try_recv() {
            Ok(report) => Ok(Some(report)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => WorkerSnafu.fail(),
        }
    }

    pub(super) fn cancel(&mut self) {
        if let Some(cancel) = self._cancel.take() {
            // the worker may have finished already, which is fine
            let _sent = cancel.send(());
        }
    }
}

fn _run(
    request: Option<Request>,
    channels: Channels,
) -> Result<Report, Error> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context(RuntimeSnafu)?;
    let outcome = request.map(|request| {
        _execute(request._operation(channels), &runtime)
    });
    Ok(Report {
        outcome,
        readers: runtime.block_on(reader::inventory()),
    })
}

fn _execute(
    operation: Operation,
    runtime: &Runtime,
) -> Result<Outcome, Error> {
    if privilege::required(&operation.task) {
        return Ok(privilege::execute(operation)?);
    }
    Ok(runtime.block_on(reader::execute(operation))?)
}
