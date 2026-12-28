use super::{
    Error,
    error::{NoWorkerSnafu, RuntimeSnafu, WorkerSnafu},
    state::{Operation, Request, State},
};
use crate::{
    hardware,
    image::{self, Backup, Flash},
    storage::{
        self, Bus, FormatRequest, Mount, MountRequest,
        PrepareRequest, Storage,
    },
};
use snafu::{OptionExt, ResultExt};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};
use tokio::task::JoinHandle;

pub enum Outcome {
    Message(String),
    Browse(Mount),
}

pub struct Snapshot {
    hardware: Result<Vec<hardware::Device>, hardware::Error>,
    storage: Result<Storage, storage::Error>,
}

#[derive(Default)]
pub struct Work {
    pub snapshot: Option<JoinHandle<Snapshot>>,
    _task: Option<Task>,
}

struct Task {
    _thread: Option<thread::JoinHandle<Result<Outcome, Error>>>,
    _cancel: Arc<AtomicBool>,
    _cancelable: bool,
    _receiver: mpsc::Receiver<image::Progress>,
}

struct Feed {
    cancel: Arc<AtomicBool>,
    sender: mpsc::SyncSender<image::Progress>,
}

impl Work {
    pub fn refresh(&mut self) {
        self.snapshot = Some(tokio::spawn(async {
            let hardware = hardware::list();
            let storage = match Bus::open().await {
                Ok(bus) => bus.snapshot().await,
                Err(error) => Err(error),
            };
            Snapshot { hardware, storage }
        }));
    }

    pub fn start(
        &mut self,
        request: Request,
    ) -> Option<&'static str> {
        if self._task.is_some() {
            return None;
        }
        let label = request.operation.label();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        let (sender, receiver) = mpsc::sync_channel(32);
        let cancelable = request.operation.cancelable();
        let thread = thread::spawn(move || {
            _execute(
                request,
                &Feed {
                    cancel: flag,
                    sender,
                },
            )
        });
        self._task = Some(Task {
            _thread: Some(thread),
            _cancel: cancel,
            _cancelable: cancelable,
            _receiver: receiver,
        });
        Some(label)
    }

    pub fn cancel(&self, state: &mut State) {
        let Some(task) = &self._task else { return };
        if task._cancelable {
            task._cancel.store(true, Ordering::Relaxed);
            state.message = "Canceling image operation…".into();
        } else {
            state.message =
                "Waiting for UDisks2 to complete the operation"
                    .into();
        }
    }

    pub async fn collect(
        &mut self,
        state: &mut State,
    ) -> Option<Mount> {
        self._collect_snapshot(state).await;
        let task = self._task.as_ref()?;
        if let Some(progress) = task._receiver.try_iter().last() {
            state.progress = Some(progress);
        }
        if !task
            ._thread
            .as_ref()
            .is_some_and(thread::JoinHandle::is_finished)
        {
            return None;
        }
        let mut task = self._task.take()?;
        state.busy = None;
        state.progress = None;
        match task._join() {
            Ok(Outcome::Browse(mount)) => return Some(mount),
            Ok(Outcome::Message(message)) => state.message = message,
            Err(error) => {
                state.message = _plain(&tui::error_chain(&error));
            }
        }
        if let Some(snapshot) = self.snapshot.take() {
            snapshot.abort();
        }
        self.refresh();
        None
    }

    async fn _collect_snapshot(&mut self, state: &mut State) {
        if !self
            .snapshot
            .as_ref()
            .is_some_and(JoinHandle::is_finished)
        {
            return;
        }
        let Some(task) = self.snapshot.take() else {
            return;
        };
        let snapshot = match task.await {
            Ok(snapshot) => snapshot,
            Err(error) => {
                state.storage_ok = false;
                state.message = tui::error_chain(&error);
                return;
            }
        };
        match snapshot.hardware {
            Ok(devices) => state.update_devices(devices),
            Err(error) => state.message = tui::error_chain(&error),
        }
        match snapshot.storage {
            Ok(storage) => state.update(storage),
            Err(error) => {
                state.storage_ok = false;
                state.storage = Storage::default();
                state.message = tui::error_chain(&error);
            }
        }
    }
}

impl Task {
    fn _join(&mut self) -> Result<Outcome, Error> {
        let thread = self._thread.take().context(NoWorkerSnafu)?;
        let Ok(outcome) = thread.join() else {
            return WorkerSnafu.fail();
        };
        outcome
    }
}

impl Drop for Task {
    fn drop(&mut self) {
        self._cancel.store(true, Ordering::Relaxed);
        if let Some(thread) = self._thread.take() {
            let _joined = thread.join();
        }
    }
}

// D-Bus puts its own name for the error before the readable part
fn _plain(message: &str) -> String {
    message
        .split(' ')
        .filter(|word| {
            !(word.starts_with("org.freedesktop.")
                && word.ends_with(':'))
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn _execute(request: Request, feed: &Feed) -> Result<Outcome, Error> {
    // a full channel drops the sample, the next one replaces it anyway
    let mut report = |progress| {
        let _sent = feed.sender.try_send(progress);
    };
    let control = image::Control {
        cancel: &feed.cancel,
        report: &mut report,
    };
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context(RuntimeSnafu)?
        .block_on(_operate(request, control))
}

async fn _operate(
    request: Request,
    control: image::Control<'_>,
) -> Result<Outcome, Error> {
    let Request { target, operation } = request;
    let target = &target;
    if operation.needs_unmount() {
        Bus::open().await?.release(target).await?;
    }
    let message = match operation {
        Operation::Browse => {
            return Ok(Outcome::Browse(_browse(target).await?));
        }
        Operation::Mount(readonly) => {
            let request = MountRequest { target, readonly };
            let path = Bus::open().await?.mount(request).await?;
            format!("Mounted at {path}")
        }
        Operation::Unmount => {
            Bus::open().await?.unmount(target).await?;
            "Volume unmounted".into()
        }
        Operation::Eject => Bus::open().await?.eject(target).await?,
        Operation::Flash(path) => {
            let flash = Flash {
                image: &path,
                device: target,
                verify: true,
            };
            image::flash(flash, control).await?;
            "Image written and verified".into()
        }
        Operation::Backup(path) => {
            let backup = Backup {
                device: target,
                image: &path,
            };
            image::backup(backup, control).await?;
            format!("Drive backup saved to {}", path.display())
        }
        Operation::Format { fs, label } => {
            let format = FormatRequest {
                target,
                format: fs,
                label: &label,
            };
            Bus::open().await?.format(format).await?;
            "The partition is empty and ready".into()
        }
        Operation::Prepare { fs, table, label } => {
            let format = FormatRequest {
                target,
                format: fs,
                label: &label,
            };
            let prepare = PrepareRequest { format, table };
            Bus::open().await?.prepare(prepare).await?;
            "The drive is empty and ready".into()
        }
    };
    Ok(Outcome::Message(message))
}

async fn _browse(target: &storage::Block) -> Result<Mount, Error> {
    let bus = Bus::open().await?;
    let storage = bus.snapshot().await?;
    let block = storage.volume(&target.device)?;
    target.same(block)?;
    if block.mounts.is_empty() {
        bus.mount(MountRequest {
            target,
            readonly: false,
        })
        .await?;
    }
    let storage = bus.snapshot().await?;
    let block = storage.volume(&target.device)?;
    target.same(block)?;
    Ok(Mount::open(block)?)
}

#[cfg(test)]
#[path = "../../tests/unit/message.rs"]
mod tests;
