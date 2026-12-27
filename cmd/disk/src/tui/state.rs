use super::{
    Error,
    browser::Browser,
    error::{DirectorySnafu, OpenSnafu},
    worker::{self, Observation, Request},
};
use crate::{
    filesystem::{self, Mount, Space},
    scan::{Event, Scan},
};
use ratatui::widgets::ListState;
use snafu::{ResultExt, ensure};
use std::{
    collections::VecDeque,
    path::Path,
    sync::{Arc, mpsc::Receiver},
    time::{Duration, Instant},
};

pub enum Popup {
    Text(String),
    Location(String),
    Mounts {
        rows: Vec<Mount>,
        selection: ListState,
    },
}

pub struct Progress {
    pub started: Instant,
    pub finished: Option<Duration>,
}

pub struct State {
    pub browser: Browser,
    pub scan: Option<Scan>,
    pub progress: Progress,
    pub space: Option<Space>,
    pub observation: Option<Observation>,
    pub popup: Option<Popup>,
    pub details: bool,
    pub scroll: u16,
    pub device: usize,
    pub cancelled: bool,
    pub scan_errors: usize,
    pub unreadable: usize,
    pub message: String,
    pub errors: VecDeque<String>,
    pub elevated: bool,
    _observation: Option<Receiver<Observed>>,
    _capacity: Option<Receiver<Sampled>>,
    _mounts: Option<Receiver<Listed>>,
    _sampled: Instant,
    _ranked: Instant,
}

type Observed = Result<Observation, filesystem::Error>;

type Sampled = Result<Space, filesystem::Error>;

type Listed = Result<Vec<Mount>, filesystem::Error>;

const CAPACITY: Duration = Duration::from_secs(2);

// ranking the largest files walks the whole subtree, so during a scan it
// runs at most once a second instead of every frame
const RANKING: Duration = Duration::from_secs(1);

const HISTORY: usize = 100;

impl State {
    pub fn new(root: &Path) -> Result<Self, Error> {
        let root =
            root.canonicalize().context(OpenSnafu { path: root })?;
        ensure!(root.is_dir(), DirectorySnafu { path: &root });
        let scan = Scan::start(root);
        let mut state = Self {
            browser: Browser::new(Arc::clone(&scan.tree)),
            scan: Some(scan),
            progress: Progress {
                started: Instant::now(),
                finished: None,
            },
            space: None,
            observation: None,
            popup: None,
            details: false,
            scroll: 0,
            device: 0,
            cancelled: false,
            scan_errors: 0,
            unreadable: 0,
            message: String::new(),
            errors: VecDeque::new(),
            elevated: false,
            _observation: None,
            _capacity: None,
            _mounts: None,
            _sampled: Instant::now(),
            _ranked: Instant::now(),
        };
        state.observe();
        state._sample();
        Ok(state)
    }

    pub fn open(&mut self, root: &Path) -> Result<(), Error> {
        let elevated = self.elevated;
        let mut next = Self::new(root)?;
        next.elevated = elevated;
        if elevated {
            next.observe();
        }
        *self = next;
        Ok(())
    }

    pub fn observe(&mut self) {
        let request = Request {
            root: self.browser.path(self.browser.current),
            elevated: self.elevated,
        };
        self._observation =
            Some(worker::start(move || worker::observe(&request)));
    }

    pub fn mounts(&mut self) {
        self._mounts = Some(worker::start(filesystem::mounts));
    }

    pub fn cancel(&mut self) {
        self.cancelled = self.scan.take().is_some();
        if self.cancelled {
            self.progress.finished =
                Some(self.progress.started.elapsed());
            self.message = "Scan cancelled, sizes are partial".into();
        }
    }

    pub fn fail(&mut self, message: String) {
        self.message.clone_from(&message);
        self._remember(message);
    }

    pub fn tick(&mut self) {
        self._drain();
        self._refresh();
        if let Some(observed) = _poll(&mut self._observation) {
            self._observed(observed);
        }
        if let Some(sampled) = _poll(&mut self._capacity) {
            match sampled {
                Ok(space) => self.space = Some(space),
                Err(error) => self.fail(tui::error_chain(&error)),
            }
        }
        if let Some(listed) = _poll(&mut self._mounts) {
            self._listed(listed);
        }
        if self._capacity.is_none()
            && self._sampled.elapsed() >= CAPACITY
        {
            self._sample();
        }
    }

    fn _drain(&mut self) {
        let events: Vec<_> = self
            .scan
            .as_ref()
            .map(|scan| scan.events.try_iter().collect())
            .unwrap_or_default();
        for event in events {
            self._event(event);
        }
    }

    fn _event(&mut self, event: Event) {
        match event {
            Event::Unreadable(error) => {
                self.unreadable = self.unreadable.saturating_add(1);
                self._remember(tui::error_chain(&error));
            }
            Event::Failed(error) => {
                self.scan_errors = self.scan_errors.saturating_add(1);
                self._remember(tui::error_chain(&error));
            }
            Event::Finished => {
                self.scan = None;
                self.progress.finished =
                    Some(self.progress.started.elapsed());
            }
        }
    }

    fn _refresh(&mut self) {
        let searched = self.browser.searched();
        let due = self.browser.grown()
            && (!self.browser.largest
                || self.scan.is_none()
                || self._ranked.elapsed() >= RANKING);
        if due || searched {
            self.browser.rebuild();
            self._ranked = Instant::now();
        }
    }

    fn _observed(&mut self, observed: Observed) {
        match observed {
            Ok(observation) => {
                self.space =
                    Some(observation.filesystem.space.clone());
                self.observation = Some(observation);
                self.device = 0;
            }
            Err(error) => self.fail(tui::error_chain(&error)),
        }
    }

    fn _listed(&mut self, listed: Listed) {
        match listed {
            Ok(rows) => {
                self.popup = Some(Popup::Mounts {
                    selection: ListState::default().with_selected(
                        (!rows.is_empty()).then_some(0),
                    ),
                    rows,
                });
            }
            Err(error) => self.fail(tui::error_chain(&error)),
        }
    }

    fn _remember(&mut self, message: String) {
        if self.errors.back() == Some(&message) {
            return;
        }
        if self.errors.len() == HISTORY {
            self.errors.pop_front();
        }
        self.errors.push_back(message);
    }

    fn _sample(&mut self) {
        let root = self.browser.path(self.browser.current);
        self._capacity =
            Some(worker::start(move || filesystem::capacity(&root)));
        self._sampled = Instant::now();
    }
}

// a worker sends exactly once, so the slot empties after its answer
fn _poll<T>(slot: &mut Option<Receiver<T>>) -> Option<T> {
    let value = slot.as_ref()?.try_recv().ok()?;
    *slot = None;
    Some(value)
}
