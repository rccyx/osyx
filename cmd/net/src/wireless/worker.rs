use super::{
    Error, Execution,
    bus::Bus,
    error::{BusySnafu, RuntimeSnafu, SpawnSnafu, StoppedSnafu},
    host,
    link::{Observer, View},
};
use crate::{
    model::{Outcome, Request, Snapshot},
    prompt::Prompt,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    ops::ControlFlow,
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender, TryRecvError},
    thread::{self, JoinHandle},
    time::Duration,
};
use tokio::{
    runtime,
    sync::{mpsc as async_mpsc, oneshot, watch},
    time::MissedTickBehavior,
};

pub enum Notice {
    Snapshot(Result<Snapshot, Error>),
    Offline(Error),
    Prompt(Prompt),
    Finished(Result<Outcome, Error>),
}

// registry is a maker list path that replaces the search of the
// distro package paths
pub struct Launch {
    pub view: View,
    pub registry: Option<PathBuf>,
}

pub struct Worker {
    _commands: Option<async_mpsc::UnboundedSender<Command>>,
    _notices: Receiver<Notice>,
    _view: watch::Sender<View>,
    _cancel: Option<oneshot::Sender<()>>,
    _thread: Option<JoinHandle<()>>,
}

#[derive(Clone, Copy)]
enum Delivery {
    Interactive,
    Command,
}

struct Startup {
    launch: Launch,
    delivery: Delivery,
}

enum Command {
    Run(Box<Job>),
    Refresh,
}

struct Job {
    request: Request,
    cancel: oneshot::Receiver<()>,
}

struct Pump {
    notices: Sender<Notice>,
    visible: watch::Receiver<View>,
    delivery: Delivery,
    observer: Observer,
    bus: Option<Bus>,
}

const TICK: Duration = Duration::from_secs(2);

impl Worker {
    pub fn start(launch: Launch) -> Result<Self, Error> {
        Self::_start(Startup {
            launch,
            delivery: Delivery::Command,
        })
    }

    pub fn interactive(
        registry: Option<PathBuf>,
    ) -> Result<Self, Error> {
        Self::_start(Startup {
            launch: Launch {
                view: View::Off,
                registry,
            },
            delivery: Delivery::Interactive,
        })
    }

    pub fn submit(&mut self, request: Request) -> Result<(), Error> {
        let idle = self
            ._cancel
            .as_ref()
            .is_none_or(oneshot::Sender::is_closed);
        ensure!(idle, BusySnafu);
        let (cancel, signal) = oneshot::channel();
        let job = Command::Run(Box::new(Job {
            request,
            cancel: signal,
        }));
        self._send(job)?;
        self._cancel = Some(cancel);
        Ok(())
    }

    pub fn observe(&self, view: View) {
        if *self._view.borrow() != view {
            self._view.send_replace(view);
        }
    }

    pub fn refresh(&self) -> Result<(), Error> {
        self._send(Command::Refresh)
    }

    pub fn cancel(&mut self) {
        if let Some(cancel) = self._cancel.take() {
            // a finished job already dropped its receiver, nothing to stop
            let _finished = cancel.send(());
        }
    }

    pub fn try_recv(&self) -> Result<Option<Notice>, Error> {
        match self._notices.try_recv() {
            Ok(notice) => Ok(Some(notice)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => StoppedSnafu.fail(),
        }
    }

    pub fn recv(&self) -> Result<Notice, Error> {
        self._notices
            .recv()
            .map_err(|_disconnected| StoppedSnafu.build())
    }

    fn _start(startup: Startup) -> Result<Self, Error> {
        let runtime = runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .context(RuntimeSnafu)?;
        let (commands, incoming) = async_mpsc::unbounded_channel();
        let (notices, received) = mpsc::channel();
        let Startup { launch, delivery } = startup;
        let (view, visible) = watch::channel(launch.view);
        let pump = Pump {
            notices,
            visible,
            delivery,
            observer: Observer::new(launch.registry),
            bus: None,
        };
        let thread = thread::Builder::new()
            .name("net-wireless".into())
            .spawn(move || runtime.block_on(_run(incoming, pump)))
            .context(SpawnSnafu)?;
        Ok(Self {
            _commands: Some(commands),
            _notices: received,
            _view: view,
            _cancel: None,
            _thread: Some(thread),
        })
    }

    fn _send(&self, command: Command) -> Result<(), Error> {
        let commands =
            self._commands.as_ref().context(StoppedSnafu)?;
        commands
            .send(command)
            .map_err(|_closed| StoppedSnafu.build())
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.cancel();
        self._commands = None;
        if let Some(thread) = self._thread.take() {
            // the thread only ends by returning, release builds abort on
            // panic, so there's no failure left to report here
            let _joined = thread.join();
        }
    }
}

impl Pump {
    async fn _turn(&mut self, command: Command) -> ControlFlow<()> {
        let host = match host::connect(&mut self.bus).await {
            Ok(host) => host,
            Err(error) => {
                return _send(
                    &self.notices,
                    _offline(&command, error),
                );
            }
        };
        let finished = match command {
            Command::Run(job) => Some(
                host.execute(Execution {
                    request: job.request,
                    cancel: job.cancel,
                    notices: self.notices.clone(),
                })
                .await,
            ),
            Command::Refresh => None,
        };
        let finished = match (self.delivery, finished) {
            (Delivery::Interactive, Some(outcome)) => {
                _send(&self.notices, Notice::Finished(outcome))?;
                None
            }
            (_, outcome) => outcome,
        };
        let view = self.visible.borrow_and_update().clone();
        let observed = host::survey(host::Survey {
            host: &host,
            observer: &mut self.observer,
            view: &view,
        })
        .await;
        _send(&self.notices, Notice::Snapshot(observed))?;
        finished.map_or(ControlFlow::Continue(()), |outcome| {
            _send(&self.notices, Notice::Finished(outcome))
        })
    }
}

async fn _run(
    mut incoming: async_mpsc::UnboundedReceiver<Command>,
    mut pump: Pump,
) {
    let mut tick = tokio::time::interval(TICK);
    tick.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        let command = tokio::select! {
            biased;
            command = incoming.recv() => command,
            changed = pump.visible.changed() => _refresh(changed),
            _ = tick.tick() => Some(Command::Refresh),
        };
        let Some(command) = command else {
            return;
        };
        if pump._turn(command).await.is_break() {
            return;
        }
        tick.reset();
    }
}

const fn _refresh(
    changed: Result<(), watch::error::RecvError>,
) -> Option<Command> {
    match changed {
        Ok(()) => Some(Command::Refresh),
        // the worker handle dropped its view sender, so it's shutting down
        Err(_closed) => None,
    }
}

const fn _offline(command: &Command, error: Error) -> Notice {
    match command {
        Command::Run(_) => Notice::Offline(error),
        Command::Refresh => Notice::Snapshot(Err(error)),
    }
}

// a closed channel means the front end is gone and the loop should stop
fn _send(
    notices: &Sender<Notice>,
    notice: Notice,
) -> ControlFlow<()> {
    match notices.send(notice) {
        Ok(()) => ControlFlow::Continue(()),
        Err(_closed) => ControlFlow::Break(()),
    }
}
