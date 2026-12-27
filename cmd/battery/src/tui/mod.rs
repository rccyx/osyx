use crate::power;
use error::PollSnafu;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use snafu::ResultExt;
use state::State;
use std::{
    path::Path,
    time::{Duration, Instant},
};
use tui::{Input, Scene, Session};

pub use error::Error;

mod charge;
mod error;
mod readout;
mod state;
#[cfg(test)]
#[path = "../../tests/unit/tui.rs"]
mod tests;
mod view;

const POWER_SUPPLIES: &str = "/sys/class/power_supply";

const REFRESH: Duration = Duration::from_secs(1);

const FRAME: Duration = Duration::from_millis(100);

pub fn run() -> Result<(), Error> {
    let mut session = Session::open(Input::Keys)?;
    let mut state = State::default();
    state.observe(power::read(Path::new(POWER_SUPPLIES)));
    let mut sampled = Instant::now();
    let mut animated = Instant::now();
    loop {
        if sampled.elapsed() >= REFRESH {
            state.observe(power::read(Path::new(POWER_SUPPLIES)));
            sampled = Instant::now();
        }
        session.draw(|frame, theme| {
            view::draw(
                frame,
                Scene {
                    state: &state,
                    theme,
                },
            );
        })?;
        if let Some(key) =
            tui::poll_press(FRAME).context(PollSnafu)?
            && _key(&mut state, key)
        {
            return Ok(());
        }
        if animated.elapsed() >= FRAME {
            state.tick = state.tick.wrapping_add(1);
            animated = Instant::now();
        }
    }
}

fn _key(state: &mut State, key: KeyEvent) -> bool {
    if tui::is_interrupt(key) {
        return true;
    }
    match key.code {
        KeyCode::Esc if state.help => state.help = false,
        KeyCode::Char('q') | KeyCode::Esc => return true,
        KeyCode::Char('?') => state.help = !state.help,
        KeyCode::Tab | KeyCode::Right | KeyCode::Down => {
            state.navigate(true);
        }
        KeyCode::BackTab | KeyCode::Left | KeyCode::Up => {
            state.navigate(false);
        }
        KeyCode::Char('r') => {
            state.observe(power::read(Path::new(POWER_SUPPLIES)));
        }
        _ => {}
    }
    false
}
