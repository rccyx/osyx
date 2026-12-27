use error::PollSnafu;
use proc::{
    Action, Details, Identity, Monitor, Process, Snapshot, signal,
};
use ratatui::{crossterm::event::Event, widgets::TableState};
use rows::{Order, Row};
use snafu::ResultExt;
use std::{
    collections::HashSet,
    time::{Duration, Instant},
};
use tui::{Input, Session};

pub use error::Error;

mod error;
mod events;
mod rows;
#[cfg(test)]
#[path = "../../tests/unit/ui.rs"]
mod tests;
mod view;

const REFRESH: Duration = Duration::from_secs(1);
const POLL: Duration = Duration::from_millis(250);
const GONE: &str = "Process exited or is no longer visible";

struct App {
    snapshot: Snapshot,
    rows: Vec<Row>,
    cursor: TableState,
    jump: Option<usize>,
    order: Order,
    own: bool,
    tree: bool,
    query: String,
    searching: bool,
    search_before: String,
    marks: HashSet<Identity>,
    inspected: Option<Identity>,
    details: Option<Details>,
    detail_error: Option<String>,
    scroll: u16,
    pending: Option<Pending>,
    notice: String,
    uid: u32,
}

struct Pending {
    action: Action,
    ids: Vec<Identity>,
}

struct Screen {
    _monitor: Monitor,
    _app: App,
    _session: Session,
    _sampled: Instant,
}

pub fn run() -> Result<(), Error> {
    let mut monitor = Monitor::new();
    let app = App::new(monitor.sample()?);
    let mut screen = Screen {
        _monitor: monitor,
        _app: app,
        _session: Session::open(Input::Paste)?,
        _sampled: Instant::now(),
    };
    while !screen._step()? {}
    Ok(())
}

impl Screen {
    fn _step(&mut self) -> Result<bool, Error> {
        if self._sampled.elapsed() >= REFRESH {
            self._refresh();
        }
        let app = &mut self._app;
        self._session.draw(|frame, theme| {
            view::draw(frame, tui::Scene { state: app, theme });
        })?;
        let Some(event) = tui::poll_event(POLL).context(PollSnafu)?
        else {
            return Ok(false);
        };
        let inspected = self._app.inspected;
        if !self._app.event(event) {
            return Ok(true);
        }
        if self._app.inspected != inspected {
            self._app.inspect(&mut self._monitor);
        }
        Ok(false)
    }

    // a failed refresh keeps the last snapshot on screen and says why
    fn _refresh(&mut self) {
        match self._monitor.sample() {
            Ok(snapshot) => self._app.update(snapshot),
            Err(error) => {
                let chain = tui::error_chain(&error);
                self._app.notice = format!("Refresh failed: {chain}");
            }
        }
        self._app.inspect(&mut self._monitor);
        self._sampled = Instant::now();
    }
}

impl App {
    fn new(snapshot: Snapshot) -> Self {
        let mut app = Self {
            snapshot,
            rows: Vec::new(),
            cursor: TableState::default(),
            jump: None,
            order: Order::Cpu,
            own: false,
            tree: false,
            query: String::new(),
            searching: false,
            search_before: String::new(),
            marks: HashSet::new(),
            inspected: None,
            details: None,
            detail_error: None,
            scroll: 0,
            pending: None,
            notice: String::new(),
            uid: rustix::process::getuid().as_raw(),
        };
        app.rebuild(None);
        app
    }

    fn selected(&self) -> Option<&Process> {
        let row = self.rows.get(self.cursor.selected()?)?;
        self.snapshot.processes.get(row.index)
    }

    fn update(&mut self, snapshot: Snapshot) {
        // a live sort can move the previous process hundreds of rows,
        // so flat lists keep the current rank and the tree keeps the
        // process
        let selected = if self.tree && self.query.is_empty() {
            self.selected().map(|process| process.id)
        } else {
            None
        };
        self.snapshot = snapshot;
        let living: HashSet<_> = self
            .snapshot
            .processes
            .iter()
            .map(|process| process.id)
            .collect();
        self.marks.retain(|id| living.contains(id));
        self.rebuild(selected);
    }

    fn rebuild(&mut self, selected: Option<Identity>) {
        self.rows = rows::build(self);
        let next = selected
            .and_then(|id| self._position(id))
            .or_else(|| self._clamped());
        self.cursor.select(next);
    }

    fn _position(&self, id: Identity) -> Option<usize> {
        let processes = &self.snapshot.processes;
        self.rows.iter().position(|row| {
            processes
                .get(row.index)
                .is_some_and(|process| process.id == id)
        })
    }

    fn _clamped(&self) -> Option<usize> {
        let last = self.rows.len().checked_sub(1)?;
        Some(self.cursor.selected().unwrap_or(0).min(last))
    }

    fn sort(&mut self, order: Order) {
        self.order = order;
        // a global ranking and a parent and child hierarchy can't coexist
        self.tree = false;
        self.cursor = TableState::default();
        self.rebuild(None);
    }

    fn refresh_rows(&mut self) {
        self.rebuild(self.selected().map(|process| process.id));
    }

    fn inspect(&mut self, monitor: &mut Monitor) {
        self.details = None;
        self.detail_error = None;
        let Some(id) = self.inspected else {
            return;
        };
        if self.snapshot.find(id).is_none() {
            self.detail_error = Some(GONE.into());
            return;
        }
        match monitor.inspect(id) {
            Ok(details) => self.details = Some(details),
            Err(error) => {
                self.detail_error = Some(tui::error_chain(&error));
            }
        }
    }

    fn request(&mut self, action: Action) {
        let mut ids: Vec<_> = if let Some(id) = self.inspected {
            self.snapshot.find(id).map(|_| id).into_iter().collect()
        } else if self.marks.is_empty() {
            self.selected()
                .map(|process| process.id)
                .into_iter()
                .collect()
        } else {
            self.marks.iter().copied().collect()
        };
        ids.sort_unstable();
        if !ids.is_empty() {
            self.pending = Some(Pending { action, ids });
        }
    }

    // every target gets its signal even after one fails, and the
    // notice reports the last failure
    fn confirm(&mut self) {
        let Some(Pending { action, ids }) = self.pending.take()
        else {
            return;
        };
        let mut failure = None;
        let delivered: Vec<_> = ids
            .iter()
            .copied()
            .filter(|id| {
                signal(*id, action)
                    .map_err(|error| failure = Some(error))
                    .is_ok()
            })
            .collect();
        self.marks.retain(|id| !delivered.contains(id));
        let summary = format!(
            "{}: {}/{} signals sent",
            action.label(),
            delivered.len(),
            ids.len()
        );
        self.notice = match failure {
            Some(error) => {
                format!("{summary} · {}", tui::error_chain(&error))
            }
            None => summary,
        };
    }

    fn event(&mut self, event: Event) -> bool {
        events::handle(self, event)
    }
}
