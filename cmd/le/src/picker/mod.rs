mod error;
mod state;
mod view;
mod worker;

use crate::envfile::Selection;
use error::PollSnafu;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind,
};
use snafu::ResultExt;
use state::State;
use std::time::Duration;
use tui::{Input, Scene, Session};
use worker::Worker;

pub use error::Error;

enum Action {
    Continue,
    Cancel,
    Apply,
}

pub fn run() -> Result<Option<Selection>, Error> {
    let mut session = Session::open_tty(Input::Paste)?;
    let worker = Worker::start();
    let mut state = State::default();
    let mut redraw = true;
    loop {
        for message in worker.messages.try_iter() {
            state.receive(message);
            state.request(&worker)?;
            redraw = true;
        }
        if redraw {
            _draw(&mut session, &mut state)?;
            redraw = false;
        }
        let Some(input) = tui::poll_event(Duration::from_millis(40))
            .context(PollSnafu)?
        else {
            continue;
        };
        redraw = true;
        match _event(&mut state, input) {
            Action::Cancel => return Ok(None),
            Action::Apply => return state.take_selection(),
            Action::Continue => (),
        }
        state.request(&worker)?;
    }
}

fn _draw(
    session: &mut Session,
    state: &mut State,
) -> Result<(), Error> {
    session.draw(|frame, theme| {
        view::draw(frame, Scene { state, theme });
    })?;
    Ok(())
}

fn _event(state: &mut State, input: Event) -> Action {
    match input {
        Event::Key(key) if key.kind != KeyEventKind::Release => {
            _key(state, key)
        }
        Event::Paste(text) if state.filtering => {
            tui::append_paste(&mut state.query, &text);
            state.filter();
            Action::Continue
        }
        _ => Action::Continue,
    }
}

fn _key(state: &mut State, key: KeyEvent) -> Action {
    if tui::is_interrupt(key) {
        return Action::Cancel;
    }
    if state.filtering {
        _filter(state, key.code);
        return Action::Continue;
    }
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => Action::Cancel,
        KeyCode::Enter
            if state.preview.as_ref().is_some_and(Result::is_ok) =>
        {
            Action::Apply
        }
        _ => {
            _browse(state, key.code);
            Action::Continue
        }
    }
}

fn _filter(state: &mut State, key: KeyCode) {
    match key {
        KeyCode::Enter | KeyCode::Esc => state.filtering = false,
        KeyCode::Backspace => {
            state.query.pop();
            state.filter();
        }
        KeyCode::Char(ch) if !ch.is_control() => {
            state.query.push(ch);
            state.filter();
        }
        _ => (),
    }
}

fn _browse(state: &mut State, key: KeyCode) {
    match key {
        KeyCode::Char('/') => {
            state.filtering = true;
            state.values_focused = false;
            state.revealed = false;
        }
        KeyCode::Tab => {
            state.values_focused = !state.values_focused;
            state.revealed = false;
        }
        KeyCode::Char('v')
            if state.keys_cursor.selected().is_some()
                && state
                    .preview
                    .as_ref()
                    .is_some_and(Result::is_ok) =>
        {
            state.values_focused = true;
            state.revealed = !state.revealed;
        }
        KeyCode::Down | KeyCode::Char('j') => state.navigate(true),
        KeyCode::Up | KeyCode::Char('k') => state.navigate(false),
        KeyCode::Char(' ') if !state.values_focused => {
            state.toggle_mark();
        }
        _ => (),
    }
}
