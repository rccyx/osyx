mod error;
mod files;
mod input;
mod pane;
mod popup;
mod selection;
mod view;
mod work;

use crate::storage::{self, Mount};
use error::{DisconnectedSnafu, NoPaneSnafu, PollSnafu};
use pane::Pane;
use popup::Popup;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind,
};
use selection::Marked;
use snafu::{IntoError, OptionExt, ResultExt};
use std::time::Duration;
use work::Work;

pub use error::Error;

pub struct State {
    pub panes: [Pane; 2],
    pub active: usize,
    pub marked: Vec<Marked>,
    pub popup: Option<Popup>,
    pub progress: String,
    pub message: String,
    pub task: Option<Work>,
    pub error: bool,
}

pub fn run(mount: &Mount) -> Result<(), Error> {
    let mut state = State {
        panes: [Pane::local()?, Pane::usb(mount)?],
        active: 1,
        marked: Vec::new(),
        popup: None,
        progress: String::new(),
        message: String::new(),
        task: None,
        error: false,
    };
    let mut session = tui::Session::open(tui::Input::Paste)?;
    loop {
        state.tick();
        session.draw(|frame, theme| {
            view::draw(
                frame,
                tui::Scene {
                    state: &mut state,
                    theme,
                },
            );
        })?;
        let Some(event) = tui::poll_event(Duration::from_millis(50))
            .context(PollSnafu)?
        else {
            continue;
        };
        if let Err(error) = mount.check() {
            _disconnected(&mut state, error)?;
            continue;
        }
        if _event(&mut state, event) {
            return Ok(());
        }
    }
}

impl State {
    pub fn pane(&self) -> Result<&Pane, Error> {
        self.panes
            .get(self.active)
            .context(NoPaneSnafu { index: self.active })
    }

    pub fn start(&mut self, job: work::Job) {
        let task = Work::start(job);
        self.message = format!("{}…", task.operation.label());
        self.error = false;
        self.progress.clear();
        self.task = Some(task);
    }

    pub fn refresh(&mut self) -> Result<(), Error> {
        for pane in &mut self.panes {
            pane.refresh()?;
        }
        Ok(())
    }

    pub fn report_error(&mut self, error: &dyn std::error::Error) {
        self.error = true;
        self.message = tui::error_chain(error);
    }

    pub fn tick(&mut self) {
        let Some(task) = &self.task else { return };
        if let Some(progress) = task.receiver.try_iter().last() {
            self.progress = task.operation.progress(&progress);
        }
        if !task.is_finished() {
            return;
        }
        let Some(mut task) = self.task.take() else {
            return;
        };
        match task.finish() {
            Ok(count) => {
                self._finished(task.operation.summary(count));
            }
            Err(error) => self.report_error(&error),
        }
        self.progress.clear();
        if let Err(error) = self.refresh() {
            self.report_error(&error);
        }
    }

    fn _finished(&mut self, summary: String) {
        self.marked.clear();
        self.error = false;
        self.message = summary;
    }
}

// a running task is canceled so its error reaches the screen first
fn _disconnected(
    state: &mut State,
    error: storage::Error,
) -> Result<(), Error> {
    let Some(task) = &state.task else {
        return Err(DisconnectedSnafu.into_error(error));
    };
    task.cancel();
    state.report_error(&error);
    Ok(())
}

fn _event(state: &mut State, event: Event) -> bool {
    match event {
        Event::Key(key) if key.kind == KeyEventKind::Press => {
            _key(state, key)
        }
        Event::Paste(text) => {
            if let Some(Popup::Name(form)) = &mut state.popup {
                tui::append_paste(&mut form.value, &text);
            }
            false
        }
        _ => false,
    }
}

fn _key(state: &mut State, key: KeyEvent) -> bool {
    if let Some(task) = &state.task {
        if key.code == KeyCode::Esc || tui::is_interrupt(key) {
            task.cancel();
            state.message = "Canceling…".into();
        }
        return false;
    }
    if tui::is_interrupt(key) {
        return state.popup.take().is_none();
    }
    let quit = if state.popup.is_some() {
        popup::key(state, key)
    } else {
        state.key(key)
    };
    quit.unwrap_or_else(|error| {
        state.report_error(&error);
        false
    })
}
