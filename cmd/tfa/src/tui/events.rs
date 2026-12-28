use super::{
    form::Form,
    state::{Popup, State},
};
use gpg_store::Name;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tui::Movement;
use zeroize::Zeroizing;

pub(super) enum Effect {
    Quit,
    Unlock(Name),
    Copy,
    Keys,
    Initialize(String),
    Remove(Name),
    Save(Form),
}

pub(super) fn handle(
    state: &mut State,
    key: KeyEvent,
) -> Option<Effect> {
    if tui::is_interrupt(key) {
        return Some(Effect::Quit);
    }
    if state.popup.is_some() {
        return _popup(state, key);
    }
    if state.searching {
        return _search(state, key.code);
    }
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => Some(Effect::Quit),
        KeyCode::Char('j') | KeyCode::Down => {
            state.navigate(true);
            None
        }
        KeyCode::Char('k') | KeyCode::Up => {
            state.navigate(false);
            None
        }
        KeyCode::Char('/') => {
            state.searching = true;
            None
        }
        _ => _action(state, key.code),
    }
}

pub(super) fn paste(state: &mut State, text: &Zeroizing<String>) {
    if let Some(Popup::Edit(form)) = &mut state.popup {
        form.append(text);
    }
}

fn _action(state: &mut State, key: KeyCode) -> Option<Effect> {
    match key {
        KeyCode::Enter if state.code.is_none() => {
            state.selected().cloned().map(Effect::Unlock)
        }
        KeyCode::Enter | KeyCode::Char('y') => Some(Effect::Copy),
        KeyCode::Char('i') => Some(Effect::Keys),
        KeyCode::Char('l') => {
            state.lock();
            None
        }
        KeyCode::Char('a' | 'e') => {
            let editing = if key == KeyCode::Char('e') {
                Some(state.selected()?.clone())
            } else {
                None
            };
            state.lock();
            state.popup = Some(Popup::Edit(Form::new(editing)));
            None
        }
        KeyCode::Char('d') => {
            state.popup =
                Some(Popup::Remove(state.selected()?.clone()));
            None
        }
        KeyCode::Char('?') => {
            state.popup = Some(Popup::Help);
            None
        }
        _ => None,
    }
}

fn _search(state: &mut State, key: KeyCode) -> Option<Effect> {
    match key {
        KeyCode::Enter => state.searching = false,
        KeyCode::Esc => {
            state.searching = false;
            state.filter.clear();
            state.filter();
        }
        KeyCode::Backspace => {
            state.filter.pop();
            state.filter();
        }
        KeyCode::Char(ch) => {
            state.filter.push(ch);
            state.filter();
        }
        _ => {}
    }
    None
}

fn _popup(state: &mut State, key: KeyEvent) -> Option<Effect> {
    if key.code == KeyCode::Esc
        || (key.code == KeyCode::Char('n')
            && matches!(
                state.popup,
                Some(Popup::Initialize(_) | Popup::Remove(_))
            ))
    {
        state.popup = None;
        return None;
    }
    match state.popup.as_mut()? {
        Popup::Edit(form) => _edit(form, key)
            .then(|| state.popup.take())
            .flatten()
            .and_then(|popup| match popup {
                Popup::Edit(form) => Some(Effect::Save(form)),
                _ => None,
            }),
        Popup::Remove(name) if key.code == KeyCode::Char('y') => {
            let name = name.clone();
            state.popup = None;
            Some(Effect::Remove(name))
        }
        Popup::Keys { keys, selection } => {
            match key.code {
                KeyCode::Down | KeyCode::Char('j') => {
                    tui::navigate(
                        selection,
                        Movement {
                            count: keys.len(),
                            forward: true,
                            wrap: true,
                        },
                    );
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    tui::navigate(
                        selection,
                        Movement {
                            count: keys.len(),
                            forward: false,
                            wrap: true,
                        },
                    );
                }
                KeyCode::Enter => {
                    let key = keys
                        .get(selection.selected()?)
                        .filter(|key| key.usable)?
                        .clone();
                    state.popup = Some(Popup::Initialize(key));
                }
                _ => {}
            }
            None
        }
        _ => _confirm(state, key.code),
    }
}

fn _confirm(state: &mut State, code: KeyCode) -> Option<Effect> {
    if code != KeyCode::Char('y') {
        return None;
    }
    if let Some(Popup::Initialize(key)) = state.popup.take() {
        Some(Effect::Initialize(key.fingerprint))
    } else {
        None
    }
}

fn _edit(form: &mut Form, key: KeyEvent) -> bool {
    match key.code {
        KeyCode::Enter => return true,
        KeyCode::Tab | KeyCode::BackTab => form.next(),
        KeyCode::Backspace => form.backspace(),
        KeyCode::Char(ch)
            if !key.modifiers.intersects(
                KeyModifiers::CONTROL | KeyModifiers::ALT,
            ) =>
        {
            form.append(&ch.to_string());
        }
        _ => {}
    }
    false
}
