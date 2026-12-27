use crate::model::Recording;
use error::PollSnafu;
use snafu::ResultExt;
use state::State;
use std::time::Duration;
use tui::{Input, Scene, Session};
use worker::{Update, Worker};

mod actions;
mod error;
mod events;
mod popup;
mod state;
#[cfg(test)]
#[path = "../../tests/unit/tui.rs"]
mod tests;
mod view;
mod worker;

pub use error::Error;

const TICK: Duration = Duration::from_millis(50);

pub fn run() -> Result<(), Error> {
    let mut session = Session::open(Input::Keys)?;
    let worker = Worker::start();
    let mut state = State::new();
    loop {
        for update in worker.updates.try_iter() {
            _update(&mut state, update);
        }
        session.draw(|frame, theme| {
            view::draw(
                frame,
                Scene {
                    state: &mut state,
                    theme,
                },
            );
        })?;
        let Some(key) = tui::poll_press(TICK).context(PollSnafu)?
        else {
            continue;
        };
        match events::handle(&mut state, key) {
            Some(events::Effect::Quit) => return Ok(()),
            Some(events::Effect::Execute(action)) => {
                worker.send(action)?;
                state.busy = true;
            }
            None => (),
        }
    }
}

fn _update(state: &mut State, update: Update) {
    match update {
        Update::Snapshot(snapshot) => {
            if !state.connected {
                state.message(Ok("Connected".into()));
            }
            state.replace(*snapshot);
        }
        Update::Message(result) => {
            state.busy = false;
            state.message(result);
        }
        Update::Recording(recording) => state.recording = recording,
        Update::Disconnected(message) => {
            state.connected = false;
            state.busy = false;
            state.recording = Recording::default();
            state.message(Err(message));
        }
    }
}
