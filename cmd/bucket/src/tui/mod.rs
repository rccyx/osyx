use crate::remote::Remote;
use error::PollSnafu;
use snafu::ResultExt;
use state::State;
use std::time::Duration;
use tui::{Input, Scene, Session};

pub use error::Error;

mod actions;
mod browser;
mod error;
mod events;
mod popup;
mod state;
#[cfg(test)]
#[path = "../../tests/unit/tui.rs"]
mod tests;
mod transfer;
mod view;
mod worker;

pub async fn run(
    remote: Remote,
    bucket: Option<String>,
) -> Result<(), Error> {
    let mut state = State::new(remote, bucket)?;
    let mut session = Session::open(Input::Keys)?;
    let outcome = _run(&mut state, &mut session).await;
    _shutdown(&mut state).await;
    outcome
}

async fn _run(
    state: &mut State,
    session: &mut Session,
) -> Result<(), Error> {
    loop {
        state.tick().await;
        if state.quitting
            && state.task.is_none()
            && state.operation.is_none()
        {
            return Ok(());
        }
        session.draw(|frame, theme| {
            view::draw(frame, Scene { state, theme });
        })?;
        let pressed = tui::poll_press(Duration::from_millis(50))
            .context(PollSnafu)?;
        let Some(key) = pressed else {
            continue;
        };
        match events::handle(state, key) {
            Ok(true) => return Ok(()),
            Ok(false) => {}
            Err(error) => state.fail(tui::error_chain(&error)),
        }
    }
}

// the session is over, so whatever these tasks return has nowhere to go
async fn _shutdown(state: &mut State) {
    if let Some(task) = state.task.take() {
        task.cancel.stop();
        let _transferred = task.handle.await;
    }
    if let Some(task) = state.operation.take() {
        let _operated = task.await;
    }
    if let Some(task) = state.listing.take() {
        task.abort();
    }
}
