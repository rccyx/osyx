use crate::{
    model::Outcome,
    prompt::{Fields, Prompt},
    readout,
    wireless::{self, Notice, View, Worker},
};
use error::{InputSnafu, SizeSnafu};
use popup::Popup;
use ratatui::crossterm::event::{Event, KeyCode};
use snafu::ResultExt;
use state::{State, Tab};
use std::{path::PathBuf, time::Duration};
use tui::{Input, Scene, Session};

pub use auth::answer;
pub use error::Error;

mod actions;
mod auth;
mod error;
mod events;
mod lists;
mod popup;
mod state;
mod view;

#[cfg(test)]
#[path = "../../tests/unit/tui.rs"]
mod tests;

const POLL: Duration = Duration::from_millis(100);
const MIN_WIDTH: u16 = 55;
const MIN_HEIGHT: u16 = 18;

// registry is a maker list path that replaces the distro search
pub fn run(
    device: Option<String>,
    registry: Option<PathBuf>,
) -> Result<(), Error> {
    let mut worker = Worker::interactive(registry)?;
    let mut session = Session::open(Input::Paste)?;
    let mut state = State::new(device, Tab::Networks);
    state.log("r scans · Enter connects · a selects an interface");
    loop {
        _drain(&mut state, &worker)?;
        _observe(&state, &worker)?;
        session.draw(|frame, theme| {
            let scene = Scene {
                state: &mut state,
                theme,
            };
            view::draw(frame, scene);
        })?;
        let Some(event) =
            tui::poll_event(POLL).context(InputSnafu)?
        else {
            continue;
        };
        if !_visible_input(&event, state.popup.is_some())? {
            continue;
        }
        let handled = events::handle(&mut state, event);
        let dispatched = handled.and_then(|effect| {
            let target = events::Dispatch {
                worker: &mut worker,
                effect,
            };
            events::dispatch(&mut state, target)
        });
        match dispatched {
            Ok(false) => (),
            Ok(true) => break,
            Err(error) => state.fail(&tui::error_chain(&error)),
        }
    }
    state.popup = None;
    worker.cancel();
    Ok(())
}

fn _observe(state: &State, worker: &Worker) -> Result<(), Error> {
    let name = state.selected_interface().map(str::to_owned);
    let view = if state.popup.is_some() || !_roomy()? {
        View::Off
    } else {
        match state.tab {
            Tab::Networks => View::Networks(name),
            Tab::Devices => View::Devices(name),
            Tab::Saved => View::Off,
        }
    };
    worker.observe(view);
    Ok(())
}

fn _drain(state: &mut State, worker: &Worker) -> Result<(), Error> {
    let expired = matches!(
        &state.popup,
        Some(Popup::Auth { prompt, .. }) if prompt.reply.is_closed()
    );
    if expired {
        state.popup = None;
    }
    while let Some(notice) = worker.try_recv()? {
        match notice {
            Notice::Snapshot(Ok(snapshot)) => state.replace(snapshot),
            Notice::Snapshot(Err(error)) => _stale(state, &error),
            Notice::Offline(error) => {
                _finish(state);
                _stale(state, &error);
            }
            Notice::Prompt(prompt) => _prompt(state, prompt),
            Notice::Finished(outcome) => _finished(state, outcome),
        }
    }
    Ok(())
}

fn _prompt(state: &mut State, prompt: Prompt) {
    let asking = matches!(state.popup, Some(Popup::Auth { .. }));
    if prompt.reply.is_closed() || asking {
        return;
    }
    let fields = Fields::new(prompt.username, true);
    state.popup = Some(Popup::Auth { prompt, fields });
}

fn _finished(
    state: &mut State,
    outcome: Result<Outcome, wireless::Error>,
) {
    _finish(state);
    state.observed = None;
    match outcome {
        Ok(Outcome::Qr(code)) => state.popup = Some(Popup::Qr(code)),
        Ok(outcome) => state.log(&readout::outcome(&outcome)),
        Err(error) => _report(state, &error),
    }
}

// a cancel the person asked for is news, not a failure
fn _report(state: &mut State, error: &wireless::Error) {
    let message = tui::error_chain(error);
    if error.canceled() {
        state.log(&message);
    } else {
        state.fail(&message);
    }
}

fn _finish(state: &mut State) {
    state.busy = None;
    state.cancelable = false;
    if matches!(state.popup, Some(Popup::Auth { .. })) {
        state.popup = None;
    }
}

fn _stale(state: &mut State, error: &wireless::Error) {
    let message = tui::error_chain(error);
    state.fail(&message);
    state.stale = Some(message);
}

fn _roomy() -> Result<bool, Error> {
    let (width, height) =
        ratatui::crossterm::terminal::size().context(SizeSnafu)?;
    Ok(width >= MIN_WIDTH && height >= MIN_HEIGHT)
}

// a cramped terminal hides the screen, so only exits get through
fn _visible_input(event: &Event, popup: bool) -> Result<bool, Error> {
    if _roomy()? {
        return Ok(true);
    }
    let Event::Key(key) = event else {
        return Ok(false);
    };
    Ok(key.code == KeyCode::Esc
        || tui::is_interrupt(*key)
        || (!popup && key.code == KeyCode::Char('q')))
}
