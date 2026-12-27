use crate::{
    agent::Prompt,
    bus::Bus,
    model::Snapshot,
    operation::{
        self, Error as OperationError, Execution, Outcome, Request,
    },
};
use error::{
    BusySnafu, ClosedSnafu, RuntimeSnafu, SignalsSnafu, SpawnSnafu,
    StoppedSnafu, UnavailableSnafu,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    future::poll_fn,
    num::NonZeroUsize,
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::Duration,
};
use tokio::{
    sync::{mpsc as async_mpsc, watch},
    time::MissedTickBehavior,
};
use zbus::{
    MatchRule, MessageStream, export::futures_core::Stream,
    message::Type,
};

pub use error::Error;

mod error;

const SIGNAL_BUFFER: Option<NonZeroUsize> = NonZeroUsize::new(128);
const SETTLE: Duration = Duration::from_millis(200);
const RECONCILE: Duration = Duration::from_secs(5);

pub enum Notice {
    Snapshot(Snapshot),
    Prompt(Prompt),
    DismissPrompt,
    Finished(Result<Outcome, OperationError>),
    Unavailable(Error),
}

struct Job {
    request: Request,
    cancel: watch::Receiver<bool>,
}

pub struct Worker {
    _jobs: async_mpsc::Sender<Job>,
    _notices: Receiver<Notice>,
    _cancel: Option<watch::Sender<bool>>,
    _thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    pub fn start() -> Result<Self, Error> {
        let (jobs, receiver) = async_mpsc::channel(1);
        let (notices, incoming) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("bt-dbus".into())
            .spawn(move || _thread(receiver, &notices))
            .context(SpawnSnafu)?;
        Ok(Self {
            _jobs: jobs,
            _notices: incoming,
            _cancel: None,
            _thread: Some(thread),
        })
    }

    pub fn submit(&mut self, request: Request) -> Result<(), Error> {
        ensure!(self._cancel.is_none(), BusySnafu);
        let (cancel, receiver) = watch::channel(false);
        self._jobs
            .try_send(Job {
                request,
                cancel: receiver,
            })
            .ok()
            .context(UnavailableSnafu)?;
        self._cancel = Some(cancel);
        Ok(())
    }

    pub fn cancel(&self) {
        if let Some(cancel) = &self._cancel {
            cancel.send_replace(true);
        }
    }

    pub const fn busy(&self) -> bool {
        self._cancel.is_some()
    }

    pub fn poll(&mut self) -> Result<Option<Notice>, Error> {
        match self._notices.try_recv() {
            Ok(notice) => Ok(Some(self._received(notice))),
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(mpsc::TryRecvError::Disconnected) => {
                StoppedSnafu.fail()
            }
        }
    }

    pub fn receive(&mut self) -> Result<Notice, Error> {
        let notice =
            self._notices.recv().ok().context(StoppedSnafu)?;
        Ok(self._received(notice))
    }

    fn _received(&mut self, notice: Notice) -> Notice {
        if matches!(notice, Notice::Finished(_)) {
            self._cancel = None;
        }
        notice
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.cancel();
        let (replacement, _) = async_mpsc::channel(1);
        drop(std::mem::replace(&mut self._jobs, replacement));
        if let Some(thread) = self._thread.take() {
            // closing the channel stops the loop after its discovery
            // and pairing cleanup
            let _joined = thread.join();
        }
    }
}

// a failure here has no caller left to return to, so it's handed to
// the screen as a notice
fn _thread(
    jobs: async_mpsc::Receiver<Job>,
    notices: &Sender<Notice>,
) {
    let result = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context(RuntimeSnafu)
        .and_then(|runtime| runtime.block_on(_run(jobs, notices)));
    if let Err(error) = result {
        drop(notices.send(Notice::Unavailable(error)));
    }
}

async fn _run(
    mut jobs: async_mpsc::Receiver<Job>,
    notices: &Sender<Notice>,
) -> Result<(), Error> {
    let bus = Bus::open().await?;
    let signals = _signals(&bus).await?;
    let snapshot = bus.snapshot().await?;
    if notices.send(Notice::Snapshot(snapshot)).is_err() {
        return Ok(());
    }
    let monitor = tokio::spawn(_monitor(
        bus.clone(),
        Monitor {
            signals,
            notices: notices.clone(),
        },
    ));
    while let Some(job) = jobs.recv().await {
        let execution = Execution {
            request: job.request,
            cancel: job.cancel,
            notices: notices.clone(),
        };
        let result = operation::execute(&bus, execution).await;
        if let Ok(snapshot) = bus.snapshot().await {
            drop(notices.send(Notice::Snapshot(snapshot)));
        }
        if notices.send(Notice::Finished(result)).is_err() {
            break;
        }
    }
    monitor.abort();
    Ok(())
}

async fn _signals(bus: &Bus) -> Result<MessageStream, Error> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(bus.owner.as_str())
        .build()
        .context(SignalsSnafu)?;
    MessageStream::for_match_rule(
        rule,
        &bus.connection,
        SIGNAL_BUFFER,
    )
    .await
    .context(SignalsSnafu)
}

struct Monitor {
    signals: MessageStream,
    notices: Sender<Notice>,
}

// signals only mark the snapshot dirty, and a short timer batches a
// burst of them into one refresh
async fn _monitor(bus: Bus, mut monitor: Monitor) {
    let mut timer = tokio::time::interval(SETTLE);
    let mut reconcile = tokio::time::interval(RECONCILE);
    timer.set_missed_tick_behavior(MissedTickBehavior::Skip);
    reconcile.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut dirty = false;
    loop {
        let signals = &mut monitor.signals;
        tokio::select! {
            message = poll_fn(|cx| Pin::new(&mut *signals).poll_next(cx)) => {
                if !matches!(message, Some(Ok(_))) {
                    let closed = Notice::Unavailable(ClosedSnafu.build());
                    drop(monitor.notices.send(closed));
                    break;
                }
                dirty = true;
            },
            _ = reconcile.tick() => dirty = true,
            _ = timer.tick(), if dirty => {
                dirty = false;
                if !_refresh(&bus, &monitor.notices).await {
                    break;
                }
            },
        }
    }
}

// false once the screen is gone or BlueZ stopped answering
async fn _refresh(bus: &Bus, notices: &Sender<Notice>) -> bool {
    match bus.snapshot().await {
        Ok(snapshot) => {
            notices.send(Notice::Snapshot(snapshot)).is_ok()
        }
        Err(error) => {
            drop(notices.send(Notice::Unavailable(error.into())));
            false
        }
    }
}
