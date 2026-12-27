mod error;
mod families;
mod files;
mod jobs;
mod preview;
mod specimen;
mod state;
mod view;

use error::{PollSnafu, WorkerEndedSnafu};
use jobs::{Job, Report};
use ratatui::crossterm::event::{Event, KeyEvent, KeyEventKind};
use snafu::ResultExt;
use state::{Action, State};
use std::{
    sync::mpsc::{Receiver, TryRecvError},
    time::Duration,
};
use tui::{Input, Session, graphics::Graphics};

pub use error::Error;

struct Browser {
    _session: Session,
    _graphics: Graphics,
    _state: State,
    _job: Option<Receiver<Result<Report, Error>>>,
    _specimen: Option<Receiver<preview::Report>>,
}

const TICK: Duration = Duration::from_millis(35);

pub fn run() -> Result<(), Error> {
    let mut browser = Browser::_open()?;
    let mut dirty = true;
    loop {
        dirty |= browser._collect()?;
        if dirty {
            browser._draw()?;
        }
        let event = tui::poll_event(TICK).context(PollSnafu)?;
        dirty = event.is_some();
        if event.is_some_and(|event| browser._handle(event)) {
            browser._close();
            return Ok(());
        }
    }
}

impl Browser {
    fn _open() -> Result<Self, Error> {
        Ok(Self {
            _session: Session::open(Input::Paste)?,
            _graphics: Graphics::detect(),
            _state: State::default(),
            _job: Some(jobs::start(Job::Catalog)),
            _specimen: None,
        })
    }

    // picks up finished work and starts a preview for a new selection
    fn _collect(&mut self) -> Result<bool, Error> {
        let job = _receive(&mut self._job)?;
        let specimen = _receive(&mut self._specimen)?;
        let changed = job.is_some() || specimen.is_some();
        if let Some(report) = job {
            self._state.receive(report);
        }
        if let Some(report) = specimen {
            self._state.preview.receive(preview::PreviewUpdate {
                report,
                graphics: &self._graphics,
            });
        }
        if self._specimen.is_none()
            && let Some(request) = self._state.preview_request()
        {
            self._specimen = Some(preview::start(request));
        }
        Ok(changed)
    }

    fn _draw(&mut self) -> Result<(), Error> {
        let renderer = self._graphics.label();
        let busy = self._job.is_some();
        let state = &mut self._state;
        self._session.draw(|frame, theme| {
            view::draw(
                frame,
                view::BrowserView {
                    state,
                    theme,
                    renderer,
                    busy,
                },
            );
        })?;
        Ok(())
    }

    // input waits while a job runs, so a review can't change under it
    fn _handle(&mut self, event: Event) -> bool {
        if self._job.is_some() {
            return false;
        }
        match event {
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                self._key(key)
            }
            Event::Paste(text) => {
                self._state.paste(&text);
                false
            }
            _ => false,
        }
    }

    fn _key(&mut self, key: KeyEvent) -> bool {
        let action = self._state.key(key);
        if let Action::Work(next) = action {
            self._job = Some(jobs::start(*next));
            return false;
        }
        matches!(action, Action::Quit)
    }

    // the preview thread owns a temp dir, so it gets to clean up first
    fn _close(&mut self) {
        if let Some(pending) = self._specimen.take() {
            let _finished = pending.recv();
        }
    }
}

fn _receive<T>(
    receiver: &mut Option<Receiver<T>>,
) -> Result<Option<T>, Error> {
    let Some(active) = receiver else {
        return Ok(None);
    };
    match active.try_recv() {
        Ok(value) => {
            *receiver = None;
            Ok(Some(value))
        }
        Err(TryRecvError::Empty) => Ok(None),
        Err(TryRecvError::Disconnected) => WorkerEndedSnafu.fail(),
    }
}
