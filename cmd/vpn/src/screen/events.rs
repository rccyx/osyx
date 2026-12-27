use super::{
    form::{Form, Kind},
    state::{Message, State, describe},
};
use crate::{
    app::Addition,
    profile::{Name, Rename},
};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub(super) enum Intent {
    Quit,
    Act(Effect),
}

pub(super) enum Effect {
    Connect(Name),
    Disconnect,
    Inspect(Name),
    Refresh,
    Review(Name),
    Edit(Edit),
}

pub(super) enum Edit {
    Initialize(String),
    Add(Addition),
    Rename(Rename),
    Remove(Name),
}

const PAGE: u16 = 3;

pub(super) fn handle(
    state: &mut State,
    key: KeyEvent,
) -> Option<Intent> {
    if ::tui::is_interrupt(key) {
        return _quit(state);
    }
    if state.form.is_some() {
        return _form_key(state, key).map(Intent::Act);
    }
    if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) {
        return _quit(state);
    }
    if _navigate(state, key.code) || state.task.is_some() {
        return None;
    }
    _action(state, key.code).map(Intent::Act)
}

fn _quit(state: &mut State) -> Option<Intent> {
    let Some(task) = &state.task else {
        return Some(Intent::Quit);
    };
    let message =
        format!("wait for {} to finish before quitting", task.label);
    state.log(Message::Error(message));
    None
}

fn _navigate(state: &mut State, key: KeyCode) -> bool {
    match key {
        KeyCode::Down | KeyCode::Char('j') => state.navigate(true),
        KeyCode::Up | KeyCode::Char('k') => state.navigate(false),
        KeyCode::Tab => {
            state.details_focused = !state.details_focused;
        }
        KeyCode::PageDown => {
            state.scroll = state.scroll.saturating_add(PAGE);
        }
        KeyCode::PageUp => {
            state.scroll = state.scroll.saturating_sub(PAGE);
        }
        KeyCode::Home => {
            state.scroll = 0;
            state.details_scroll = 0;
        }
        _ => return false,
    }
    true
}

fn _action(state: &mut State, key: KeyCode) -> Option<Effect> {
    let selected = state.selected().cloned();
    match key {
        KeyCode::Enter => selected.map(Effect::Connect),
        KeyCode::Char('d') => Some(Effect::Disconnect),
        KeyCode::Char('v') => selected.map(Effect::Inspect),
        KeyCode::Char('s') => Some(Effect::Refresh),
        KeyCode::Char('r') => selected.map(Effect::Review),
        _ => {
            state.form = _open(key, selected);
            None
        }
    }
}

fn _open(key: KeyCode, selected: Option<Name>) -> Option<Form> {
    match key {
        KeyCode::Char('a') => Some(Form::add()),
        KeyCode::Char('i') => Some(Form::initialize()),
        KeyCode::Char('R') => selected.map(Form::rename),
        _ => None,
    }
}

fn _form_key(state: &mut State, key: KeyEvent) -> Option<Effect> {
    let form = state.form.as_mut()?;
    if key.code == KeyCode::Esc {
        state.form = None;
        return None;
    }
    if matches!(form.kind, Kind::Remove(_)) {
        return _confirm(state, key.code);
    }
    match key.code {
        KeyCode::Enter => match form.submit() {
            Ok(edit) => Some(Effect::Edit(edit)),
            Err(error) => {
                form.error = Some(describe(&error));
                None
            }
        },
        KeyCode::Tab | KeyCode::BackTab => {
            form.next();
            None
        }
        KeyCode::Backspace => {
            form.backspace();
            None
        }
        KeyCode::Char(ch) if !_modified(key) => {
            form.type_char(ch);
            None
        }
        _ => None,
    }
}

// two separate yeses, maybe you misclicked?
fn _confirm(state: &mut State, key: KeyCode) -> Option<Effect> {
    let form = state.form.as_mut()?;
    match key {
        KeyCode::Char('y') => form.confirm().map(Effect::Edit),
        KeyCode::Char('n') => {
            state.form = None;
            None
        }
        _ => None,
    }
}

fn _modified(key: KeyEvent) -> bool {
    key.modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
}
