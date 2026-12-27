use self::{
    error::PollSnafu,
    jobs::{Request, Running},
    state::{Action, Notice, State},
};
use crate::{auth, finger::Finger, privilege};
use ratatui::{
    crossterm::event::{
        Event, KeyCode, KeyEvent, KeyEventKind, MouseButton,
        MouseEvent, MouseEventKind,
    },
    layout::{Position, Rect},
};
use snafu::ResultExt;
use std::time::{Duration, Instant};
use tui::{Input, Session};

pub use error::Error;

mod error;
mod hands;
mod jobs;
mod state;
mod view;

struct Hit {
    rect: Rect,
    finger: Finger,
}

struct Browser {
    _session: Session,
    _authentication: Vec<String>,
    _state: State,
    _running: Option<Running>,
    _hits: Vec<Hit>,
    _start: Instant,
    _exit: bool,
    _dirty: bool,
}

const FRAME: Duration = Duration::from_millis(85);

const DISCOVERING: &str = "Discovering readers…";

pub fn run() -> Result<(), Error> {
    let mut browser = Browser {
        _session: Session::open(Input::Mouse)?,
        _authentication: auth::report(),
        _state: State {
            status: DISCOVERING.into(),
            ..State::default()
        },
        _running: Some(Running::start(None)),
        _hits: Vec::new(),
        _start: Instant::now(),
        _exit: false,
        _dirty: true,
    };
    while !browser._step()? {}
    Ok(())
}

impl Browser {
    fn _step(&mut self) -> Result<bool, Error> {
        self._dirty |= self._receive()?;
        if self._exit && self._running.is_none() {
            return Ok(true);
        }
        if self._dirty || self._state.progress.is_some() {
            self._draw()?;
        }
        let Some(event) =
            tui::poll_event(FRAME).context(PollSnafu)?
        else {
            return Ok(false);
        };
        self._dirty = true;
        let action = self._input(&event);
        self._apply(action)
    }

    fn _draw(&mut self) -> Result<(), Error> {
        self._session.draw(|frame, theme| {
            self._hits = view::draw(
                frame,
                view::Screen {
                    state: &self._state,
                    auth: &self._authentication,
                    theme,
                    busy: self._running.is_some(),
                    elapsed: self._start.elapsed(),
                },
            );
        })?;
        self._dirty = false;
        Ok(())
    }

    fn _receive(&mut self) -> Result<bool, Error> {
        let Some(job) = &self._running else {
            return Ok(false);
        };
        let progress = job.progress.try_iter().last();
        if let Some(progress) = progress {
            self._state.progress = Some(progress);
        }
        let Some(report) = job.poll()? else {
            return Ok(progress.is_some());
        };
        self._state.receive(report);
        self._running = None;
        Ok(true)
    }

    fn _apply(&mut self, action: Action) -> Result<bool, Error> {
        match action {
            Action::Continue => {}
            Action::Exit => return Ok(true),
            Action::Reload => {
                self._state.message(Notice {
                    text: DISCOVERING.into(),
                    error: false,
                });
                self._running = Some(Running::start(None));
            }
            Action::Work(request) => self._work(request)?,
        }
        Ok(false)
    }

    fn _work(&mut self, request: Request) -> Result<(), Error> {
        let authorized = if request.privileged() {
            _authorize(&mut self._session)?
        } else {
            Ok(())
        };
        if let Err(error) = authorized {
            self._state.message(Notice {
                text: tui::error_chain(&error),
                error: true,
            });
            return Ok(());
        }
        self._running = Some(Running::start(Some(request)));
        Ok(())
    }

    fn _input(&mut self, event: &Event) -> Action {
        match event {
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                self._key(*key)
            }
            Event::Mouse(mouse)
                if matches!(
                    mouse.kind,
                    MouseEventKind::Down(MouseButton::Left)
                ) && self._running.is_none() =>
            {
                self._click(*mouse);
                Action::Continue
            }
            _ => Action::Continue,
        }
    }

    // while a job runs only cancel and quit reach it, every other key
    // waits so a scan can't be interrupted by a stray press
    fn _key(&mut self, key: KeyEvent) -> Action {
        let Some(job) = &mut self._running else {
            return self._state.key(key);
        };
        let quit =
            tui::is_interrupt(key) || key.code == KeyCode::Char('q');
        if quit || key.code == KeyCode::Esc {
            self._exit |= quit;
            job.cancel();
            self._state.progress = None;
            self._state.message(Notice {
                text: "Cancelling…".into(),
                error: false,
            });
        }
        Action::Continue
    }

    fn _click(&mut self, mouse: MouseEvent) {
        let point = Position::new(mouse.column, mouse.row);
        let finger = self
            ._hits
            .iter()
            .find(|hit| hit.rect.contains(point))
            .map(|hit| hit.finger);
        if let Some(finger) = finger {
            self._state.select(finger);
        }
    }
}

// the TUI hands the terminal to sudo only when it has to ask, the
// root child then runs on the cached credential
fn _authorize(
    session: &mut Session,
) -> Result<Result<(), privilege::Error>, Error> {
    if privilege::authenticated() {
        return Ok(Ok(()));
    }
    session.suspend(|| Ok::<_, Error>(privilege::authenticate()))
}
