use self::form::{Form, Intent, Stroke};
use crate::{
    clock,
    delivery::{self, Error as DeliveryError},
    queue::{Change, Mutation, Queue, Reminder},
};
use error::PollSnafu;
use ratatui::{
    crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind},
    widgets::ListState,
};
use snafu::ResultExt;
use std::{
    sync::mpsc::Receiver,
    time::{Duration, Instant},
};
use tui::{Input, Scene, Session};

pub use error::Error;

mod editor;
mod error;
mod form;
mod view;
mod wheel;

struct Agenda<'a> {
    _queue: &'a Queue,
    _rows: Vec<Reminder>,
    _selected: usize,
    _cursor: ListState,
    _history: bool,
    _details: bool,
    _form: Option<Form>,
    _status: Option<Status>,
    _now: i64,
}

struct Status {
    text: String,
    error: bool,
}

struct Screen<'a> {
    _agenda: Agenda<'a>,
    _session: &'a mut Session,
    _reports: &'a Receiver<DeliveryError>,
    _refreshed: Instant,
}

const REFRESH: Duration = Duration::from_secs(1);
const POLL: Duration = Duration::from_millis(250);

pub fn run(queue: &Queue) -> Result<(), Error> {
    let mut session = Session::open(Input::Paste)?;
    delivery::while_open(|reports| {
        let mut screen = Screen {
            _agenda: Agenda::new(queue)?,
            _session: &mut session,
            _reports: reports,
            _refreshed: Instant::now(),
        };
        while screen._step()? {}
        Ok(())
    })
}

impl<'a> Agenda<'a> {
    fn new(queue: &'a Queue) -> Result<Self, Error> {
        Ok(Self {
            _queue: queue,
            _rows: queue.list(false)?,
            _selected: 0,
            _cursor: ListState::default(),
            _history: false,
            _details: false,
            _form: None,
            _status: None,
            _now: clock::now()?,
        })
    }
}

impl Screen<'_> {
    // false once the agenda should close
    fn _step(&mut self) -> Result<bool, Error> {
        let agenda = &mut self._agenda;
        agenda._now = clock::now()?;
        if self._refreshed.elapsed() >= REFRESH {
            let refreshed = agenda._refresh();
            agenda._surface(refreshed);
            self._refreshed = Instant::now();
        }
        if let Some(error) = self._reports.try_iter().last() {
            agenda._fail(&error);
        }
        if let Some(form) = &mut agenda._form {
            form.tick(Instant::now());
        }
        self._session.draw(|frame, theme| {
            view::draw(
                frame,
                Scene {
                    state: agenda,
                    theme,
                },
            );
        })?;
        match tui::poll_event(POLL).context(PollSnafu)? {
            Some(Event::Key(key))
                if key.kind != KeyEventKind::Release =>
            {
                Ok(!tui::is_interrupt(key)
                    && self._agenda._press(key))
            }
            Some(Event::Paste(text)) => {
                self._agenda._paste(&text);
                Ok(true)
            }
            _ => Ok(true),
        }
    }
}

impl Agenda<'_> {
    // a failed action shows in the status line and the agenda stays
    // open
    fn _press(&mut self, key: KeyEvent) -> bool {
        match self._key(key) {
            Ok(open) => open,
            Err(error) => {
                self._fail(&error);
                true
            }
        }
    }

    fn _key(&mut self, key: KeyEvent) -> Result<bool, Error> {
        if self._form.is_some() {
            self._form_key(key)?;
            return Ok(true);
        }
        match key.code {
            KeyCode::Up => {
                self._selected = self._selected.saturating_sub(1);
            }
            KeyCode::Down => {
                self._selected = self
                    ._selected
                    .saturating_add(1)
                    .min(self._rows.len().saturating_sub(1));
            }
            _ if key.kind == KeyEventKind::Repeat => {}
            KeyCode::Esc if self._details => self._details = false,
            KeyCode::Esc | KeyCode::Char('q') => return Ok(false),
            KeyCode::Enter if self._current().is_some() => {
                self._details = !self._details;
            }
            KeyCode::Tab => self._toggle_history()?,
            KeyCode::Char('n') => self._open(Intent::Add),
            KeyCode::Char(code @ ('e' | 's' | 'd'))
                if !self._history =>
            {
                self._act(code)?;
            }
            _ => {}
        }
        Ok(true)
    }

    fn _form_key(&mut self, key: KeyEvent) -> Result<(), Error> {
        self._status = None;
        let Some(form) = &mut self._form else {
            return Ok(());
        };
        match key.code {
            KeyCode::Esc if !form.back() => self._form = None,
            KeyCode::Enter
                if key.kind == KeyEventKind::Press
                    && form.advance() =>
            {
                self._save()?;
            }
            KeyCode::Esc | KeyCode::Enter => {}
            _ => form.key(Stroke {
                event: key,
                at: Instant::now(),
            }),
        }
        Ok(())
    }

    // a failed save keeps the form open, and a saved reminder is
    // pending, so the history view gives way to the agenda
    fn _save(&mut self) -> Result<(), Error> {
        let Some(form) = &self._form else {
            return Ok(());
        };
        let saved = form.save(self._queue)?;
        self._form = None;
        self._status = Some(Status {
            text: saved,
            error: false,
        });
        if self._history {
            self._history = false;
            self._selected = 0;
        }
        self._refresh()
    }

    fn _act(&mut self, code: char) -> Result<(), Error> {
        let Some(row) = self._current().cloned() else {
            return Ok(());
        };
        match code {
            'e' => self._open(Intent::Edit(row)),
            's' => self._open(Intent::Snooze(row)),
            _ => self._complete(&row)?,
        }
        Ok(())
    }

    fn _complete(&mut self, row: &Reminder) -> Result<(), Error> {
        self._queue.change(Mutation {
            reminder: row,
            change: Change::Done(self._now),
        })?;
        self._status = Some(Status {
            text: format!("Completed #{}", row.id),
            error: false,
        });
        self._refresh()
    }

    fn _toggle_history(&mut self) -> Result<(), Error> {
        self._history = !self._history;
        self._selected = 0;
        self._details = false;
        self._cursor = ListState::default();
        self._refresh()
    }

    // the selection follows its reminder across refreshes, or keeps
    // its position when that reminder is gone
    fn _refresh(&mut self) -> Result<(), Error> {
        let id = self._current().map(|entry| entry.id);
        self._rows = self._queue.list(self._history)?;
        let previous =
            self._selected.min(self._rows.len().saturating_sub(1));
        self._selected = id
            .and_then(|id| {
                self._rows.iter().position(|row| row.id == id)
            })
            .unwrap_or(previous);
        Ok(())
    }

    fn _paste(&mut self, text: &str) {
        if let Some(form) = &mut self._form {
            form.paste(text);
        }
    }

    fn _surface(&mut self, outcome: Result<(), Error>) {
        if let Err(error) = outcome {
            self._fail(&error);
        }
    }

    fn _fail(&mut self, error: &dyn std::error::Error) {
        self._status = Some(Status {
            text: tui::error_chain(error),
            error: true,
        });
    }

    fn _current(&self) -> Option<&Reminder> {
        self._rows.get(self._selected)
    }

    fn _open(&mut self, intent: Intent) {
        self._status = None;
        self._form = Some(Form::new(intent, self._now));
    }
}
