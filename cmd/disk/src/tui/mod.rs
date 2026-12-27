use error::{PollSnafu, RefusedSnafu, SudoSnafu};
use events::Effect;
use ratatui::crossterm::event::{Event, KeyEventKind};
use snafu::{ResultExt, ensure};
use std::{path::Path, process::Command, time::Duration};
use tui::{Input, Scene, Session};

pub use error::Error;

mod browser;
mod error;
mod events;
mod popup;
mod readout;
mod search;
mod state;
#[cfg(test)]
#[path = "../../tests/unit/tui.rs"]
mod tests;
mod view;
mod worker;

const FRAME: Duration = Duration::from_millis(50);

pub fn run(root: &Path) -> Result<(), Error> {
    let mut state = state::State::new(root)?;
    let mut session = Session::open(Input::Keys)?;
    loop {
        state.tick();
        session.draw(|frame, theme| {
            view::draw(
                frame,
                Scene {
                    state: &mut state,
                    theme,
                },
            );
        })?;
        let Some(Event::Key(key)) =
            tui::poll_event(FRAME).context(PollSnafu)?
        else {
            continue;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        let effect = match events::handle(&mut state, key) {
            Ok(Effect::Authorize) => {
                _elevate(&mut session, &mut state)
                    .map(|()| Effect::Continue)
            }
            handled => handled,
        };
        match effect {
            Ok(Effect::Quit) => return Ok(()),
            Ok(Effect::Continue | Effect::Authorize) => {}
            Err(error) => state.fail(tui::error_chain(&error)),
        }
    }
}

fn _elevate(
    session: &mut Session,
    state: &mut state::State,
) -> Result<(), Error> {
    session.suspend(_authorize)?;
    state.elevated = true;
    state.observe();
    Ok(())
}

// sudo -v caches the credential, so smartctl later runs through
// sudo --non-interactive without the TUI running as root
fn _authorize() -> Result<(), Error> {
    let status =
        Command::new("sudo").arg("-v").status().context(SudoSnafu)?;
    ensure!(status.success(), RefusedSnafu);
    Ok(())
}
