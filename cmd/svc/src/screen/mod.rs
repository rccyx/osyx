use crate::{
    bus::{self, Bus, Request},
    journal,
    model::{Detail, Scope, Unit},
};
use error::PollSnafu;
use snafu::ResultExt;
use state::{Effect, Operation, State};
use std::{
    iter,
    time::{Duration, Instant},
};
use tokio::{sync::mpsc, task::JoinHandle};
use tui::{Input, Scene, Session};

pub use error::Error;

mod error;
mod input;
mod popup;
mod state;
mod view;

struct Snapshot {
    bus: Bus,
    units: Vec<Unit>,
}

struct Reading {
    name: String,
    detail: Detail,
}

struct Screen {
    _session: Session,
    _state: State,
    _work: Work,
    _refresh: Instant,
}

#[derive(Default)]
struct Work {
    _bus: Option<Bus>,
    _snapshot: Option<JoinHandle<Result<Snapshot, bus::Error>>>,
    _detail: Option<JoinHandle<Result<Reading, bus::Error>>>,
    _action: Option<JoinHandle<Result<(), bus::Error>>>,
    _journal: Option<JoinHandle<()>>,
    _receiver: Option<mpsc::Receiver<journal::Event>>,
}

const KEY_WAIT: Duration = Duration::from_millis(40);
const TICK: Duration = Duration::from_millis(5);
const REFRESH: Duration = Duration::from_secs(2);
const JOURNAL_BATCH: usize = 256;

pub async fn run(scope: Scope) -> Result<(), Error> {
    let mut screen = Screen {
        _session: Session::open(Input::Keys)?,
        _state: State::new(scope),
        _work: Work::default(),
        _refresh: Instant::now(),
    };
    while !screen._step().await? {}
    screen._work.reset();
    Ok(())
}

impl Screen {
    async fn _step(&mut self) -> Result<bool, Error> {
        self._work.collect(&mut self._state).await;
        self._schedule();
        self._session.draw(|frame, theme| {
            view::draw(
                frame,
                Scene {
                    state: &mut self._state,
                    theme,
                },
            );
        })?;
        let effect =
            match tui::poll_press(KEY_WAIT).context(PollSnafu)? {
                Some(key) => input::key(&mut self._state, key),
                None => Effect::None,
            };
        match effect {
            Effect::Quit => return Ok(true),
            Effect::None => {}
            Effect::Refresh => self._refresh = Instant::now(),
            Effect::Operate(operation) => self._operate(operation),
        }
        tokio::time::sleep(TICK).await;
        Ok(false)
    }

    fn _schedule(&mut self) {
        let state = &mut self._state;
        if state.changes.scope {
            self._work.reset();
            state.changes.scope = false;
            self._refresh = Instant::now();
        }
        if state.changes.journal {
            self._work.journal(state);
        }
        if Instant::now() >= self._refresh
            && !state.in_journal()
            && self._work.idle()
        {
            self._work.snapshot(state);
            self._refresh = Instant::now()
                .checked_add(REFRESH)
                .unwrap_or_else(Instant::now);
        }
        if !state.in_journal()
            && state.changes.detail
            && self._work.connected()
        {
            self._work.detail(state);
        }
    }

    // one systemd change at a time, so a second key press can't race
    // the job the first one started
    fn _operate(&mut self, operation: Operation) {
        if self._work.busy() {
            return;
        }
        let scope = self._state.scope;
        self._state.message = format!(
            "{} {}…",
            operation.action.label(),
            operation.name
        );
        self._work.act(tokio::spawn(_change(scope, operation)));
        self._state.busy = true;
    }
}

impl Work {
    const fn idle(&self) -> bool {
        self._snapshot.is_none()
    }

    const fn connected(&self) -> bool {
        self._bus.is_some()
    }

    const fn busy(&self) -> bool {
        self._action.is_some()
    }

    fn act(&mut self, task: JoinHandle<Result<(), bus::Error>>) {
        self._action = Some(task);
    }

    fn reset(&mut self) {
        _abort(self._snapshot.take());
        _abort(self._detail.take());
        _abort(self._journal.take());
        self._receiver = None;
        self._bus = None;
    }

    fn snapshot(&mut self, state: &State) {
        let scope = state.scope;
        let cached = self._bus.clone();
        self._snapshot = Some(tokio::spawn(_snapshot(scope, cached)));
    }

    fn detail(&mut self, state: &mut State) {
        _abort(self._detail.take());
        state.changes.detail = false;
        let Some(bus) = self._bus.clone() else {
            return;
        };
        let Some(unit) = state.selected().cloned() else {
            return;
        };
        self._detail = Some(tokio::spawn(_read(bus, unit)));
    }

    fn journal(&mut self, state: &mut State) {
        state.changes.journal = false;
        _abort(self._journal.take());
        self._receiver = None;
        if !state.in_journal() {
            return;
        }
        state.entries.clear();
        let (tx, rx) = mpsc::channel(JOURNAL_BATCH);
        let stream = journal::Stream {
            scope: state.scope,
            tx,
        };
        let query = state.query.clone();
        self._journal =
            Some(tokio::spawn(journal::stream(query, stream)));
        self._receiver = Some(rx);
    }

    async fn collect(&mut self, state: &mut State) {
        self._collect_snapshot(state).await;
        self._collect_detail(state).await;
        self._collect_action(state).await;
        self._drain(state);
    }

    async fn _collect_snapshot(&mut self, state: &mut State) {
        let Some(task) =
            self._snapshot.take_if(|task| task.is_finished())
        else {
            return;
        };
        match task.await {
            Ok(Ok(snapshot)) => {
                self._bus = Some(snapshot.bus);
                state.update(snapshot.units);
            }
            Ok(Err(error)) => state.disconnect(&error),
            Err(error) => state.disconnect(&error),
        }
    }

    async fn _collect_detail(&mut self, state: &mut State) {
        let Some(task) =
            self._detail.take_if(|task| task.is_finished())
        else {
            return;
        };
        match task.await {
            Ok(Ok(reading)) if state.showing(&reading.name) => {
                state.detail = reading.detail;
            }
            Ok(Err(error)) => state.fail(&error),
            // the selection moved on, or a newer read aborted this one
            Ok(Ok(_)) | Err(_) => {}
        }
    }

    async fn _collect_action(&mut self, state: &mut State) {
        let Some(task) =
            self._action.take_if(|task| task.is_finished())
        else {
            return;
        };
        state.busy = false;
        match task.await {
            Ok(Ok(())) => {
                state.message = "Operation completed".into();
            }
            Ok(Err(error)) => state.fail(&error),
            Err(error) => state.fail(&error),
        }
    }

    fn _drain(&mut self, state: &mut State) {
        let Some(receiver) = &mut self._receiver else {
            return;
        };
        // any stops at the end of the stream
        let _ended = iter::from_fn(|| receiver.try_recv().ok())
            .take(JOURNAL_BATCH)
            .any(|event| _deliver(state, event));
    }
}

fn _deliver(state: &mut State, event: journal::Event) -> bool {
    let ended = matches!(event, journal::Event::End(_));
    match event {
        journal::Event::Entry(entry) => state.push(entry),
        journal::Event::End(outcome) => state.end(outcome),
    }
    ended
}

fn _abort<T>(task: Option<JoinHandle<T>>) {
    if let Some(task) = task {
        task.abort();
    }
}

async fn _snapshot(
    scope: Scope,
    cached: Option<Bus>,
) -> Result<Snapshot, bus::Error> {
    let bus = match cached {
        Some(bus) => bus,
        None => Bus::open(scope).await?,
    };
    let units = bus.units().await?;
    Ok(Snapshot { bus, units })
}

async fn _read(bus: Bus, unit: Unit) -> Result<Reading, bus::Error> {
    let detail = bus.detail(&unit).await?;
    Ok(Reading {
        name: unit.name,
        detail,
    })
}

async fn _change(
    scope: Scope,
    operation: Operation,
) -> Result<(), bus::Error> {
    let request = Request {
        name: &operation.name,
        action: operation.action,
    };
    Bus::open(scope).await?.operate(request).await
}
