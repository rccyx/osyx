use super::{Error, error::WorkerStoppedSnafu};
use crate::{
    model::{Action, Recording, Snapshot},
    server::Server,
};
use snafu::OptionExt;
use std::{
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub(super) enum Update {
    Snapshot(Box<Snapshot>),
    Message(Result<String, String>),
    Recording(Recording),
    Disconnected(String),
}

pub(super) struct Worker {
    pub updates: Receiver<Update>,
    _actions: Option<Sender<Action>>,
    _thread: Option<JoinHandle<()>>,
}

// the server lives on the worker thread, pulse handles aren't Send
struct Link<'a> {
    _updates: &'a Sender<Update>,
    _server: Option<Server>,
    _meter: Instant,
}

const TICK: Duration = Duration::from_millis(10);

const METER: Duration = Duration::from_millis(100);

impl Worker {
    pub fn start() -> Self {
        let (actions, requests) = mpsc::channel();
        let (updates, replies) = mpsc::channel();
        let thread = thread::spawn(move || _run(&requests, &updates));
        Self {
            updates: replies,
            _actions: Some(actions),
            _thread: Some(thread),
        }
    }

    pub fn send(&self, action: Action) -> Result<(), Error> {
        let actions =
            self._actions.as_ref().context(WorkerStoppedSnafu)?;
        actions.send(action).ok().context(WorkerStoppedSnafu)
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self._actions.take();
        if let Some(thread) = self._thread.take() {
            let _joined = thread.join();
        }
    }
}

impl Link<'_> {
    // reconnects on demand, so any key retries a lost server
    fn _execute(&mut self, action: Action) {
        if self._server.is_none() {
            self._server = _connect(self._updates);
        }
        let Some(server) = &mut self._server else {
            return;
        };
        let result = server
            .execute(action)
            .map_err(|error| ::tui::error_chain(&error));
        let _sent = self._updates.send(Update::Message(result));
        _snapshot(server, self._updates);
    }

    fn _poll(&mut self) {
        let Some(server) = &mut self._server else {
            return;
        };
        let notice = match server.poll() {
            Ok(notice) => notice,
            Err(error) => {
                let chain = ::tui::error_chain(&error);
                let _sent =
                    self._updates.send(Update::Disconnected(chain));
                self._server = None;
                return;
            }
        };
        if let Some(notice) = notice {
            let _sent =
                self._updates.send(Update::Message(Err(notice)));
        }
        if server.changed() {
            _snapshot(server, self._updates);
        }
        if self._meter.elapsed() >= METER {
            let recording = Update::Recording(server.recording());
            let _sent = self._updates.send(recording);
            self._meter = Instant::now();
        }
    }
}

fn _run(requests: &Receiver<Action>, updates: &Sender<Update>) {
    let mut link = Link {
        _updates: updates,
        _server: _connect(updates),
        _meter: Instant::now(),
    };
    loop {
        match requests.recv_timeout(TICK) {
            Ok(action) => link._execute(action),
            Err(RecvTimeoutError::Timeout) => (),
            Err(RecvTimeoutError::Disconnected) => break,
        }
        link._poll();
    }
}

fn _connect(updates: &Sender<Update>) -> Option<Server> {
    match Server::connect() {
        Ok(mut server) => {
            _snapshot(&mut server, updates);
            Some(server)
        }
        Err(error) => {
            let chain = ::tui::error_chain(&error);
            let _sent = updates.send(Update::Disconnected(chain));
            None
        }
    }
}

fn _snapshot(server: &mut Server, updates: &Sender<Update>) {
    let update = match server.snapshot() {
        Ok(snapshot) => Update::Snapshot(Box::new(snapshot)),
        Err(error) => {
            Update::Message(Err(::tui::error_chain(&error)))
        }
    };
    let _sent = updates.send(update);
}
