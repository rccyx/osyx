use super::state::{Effect, Operation, Popup, State};
use crate::{
    journal::{self, Query},
    model::{Action, Scope},
};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use std::path::Path;

struct Menu {
    name: String,
    actions: Vec<Action>,
    selected: usize,
    code: KeyCode,
}

struct Typed {
    text: String,
    code: KeyCode,
}

struct FilterInput {
    query: Query,
    scope: Scope,
    code: KeyCode,
}

pub fn key(state: &mut State, key: KeyEvent) -> Effect {
    if tui::is_interrupt(key) {
        return Effect::Quit;
    }
    if state.popup.is_some() {
        return _popup(state, key.code);
    }
    match key.code {
        KeyCode::Char('q') => Effect::Quit,
        KeyCode::Tab | KeyCode::Right => {
            state.change_tab(true);
            Effect::None
        }
        KeyCode::BackTab | KeyCode::Left => {
            state.change_tab(false);
            Effect::None
        }
        KeyCode::Up | KeyCode::Char('k') => {
            state.select(false);
            Effect::None
        }
        KeyCode::Down | KeyCode::Char('j') => {
            state.select(true);
            Effect::None
        }
        KeyCode::Char('/') => {
            state.popup = Some(Popup::Search);
            Effect::None
        }
        KeyCode::Esc => {
            state.search.clear();
            state.reset_cursor();
            Effect::None
        }
        code if state.in_journal() => _journal(state, code),
        code => _unit(state, code),
    }
}

fn _unit(state: &mut State, code: KeyCode) -> Effect {
    match code {
        KeyCode::Enter if !state.busy => {
            if let Some(unit) = state.selected() {
                state.popup = Some(Popup::Actions {
                    name: unit.name.clone(),
                    actions: unit.actions(),
                    selected: 0,
                });
            }
        }
        KeyCode::Char('a') => return state.action(Action::Start),
        KeyCode::Char('s') => return state.action(Action::Stop),
        KeyCode::Char('r') => return state.action(Action::Restart),
        KeyCode::Char('e') => return state.action(Action::Enable),
        KeyCode::Char('d') => return state.action(Action::Disable),
        KeyCode::Char('l') => state.logs(),
        KeyCode::Char('t') => {
            state.kind = state.kind.next();
            state.reset_cursor();
            state.part = 0;
        }
        KeyCode::Char('f') => {
            state.filter = state.filter.saturating_add(1) % 7;
            state.reset_cursor();
        }
        KeyCode::Char('o') => {
            state.sort = state.sort.saturating_add(1) % 3;
            state.reset_cursor();
        }
        KeyCode::Char('1') => {
            state.part = 0;
            state.offset = 0;
        }
        KeyCode::Char('2') => {
            state.part = 1;
            state.offset = 0;
        }
        KeyCode::Char('3') => {
            state.part = 2;
            state.offset = 0;
        }
        KeyCode::Char('4') => {
            state.part = 3;
            state.offset = 0;
        }
        KeyCode::PageDown => {
            state.offset = state.offset.saturating_add(8);
        }
        KeyCode::PageUp => {
            state.offset = state.offset.saturating_sub(8);
        }
        KeyCode::Char('R') => return Effect::Refresh,
        _ => (),
    }
    Effect::None
}

fn _journal(state: &mut State, code: KeyCode) -> Effect {
    match code {
        KeyCode::Enter => {
            if let Some(entry) = state
                .visible_logs()
                .get(state.log_list.selected().unwrap_or(0))
            {
                state.popup = Some(Popup::Entry((*entry).clone()));
            }
        }
        KeyCode::Char('p') => {
            state.paused = !state.paused;
            if !state.paused {
                state.log_list.select(
                    state.visible_logs().len().checked_sub(1),
                );
            }
        }
        KeyCode::Char('f') => {
            state.popup = Some(Popup::Filter {
                query: state.query.clone(),
                scope: state.scope,
            });
        }
        KeyCode::Char('e') => {
            state.popup = Some(Popup::Export(String::new()));
        }
        _ => (),
    }
    Effect::None
}

fn _popup(state: &mut State, code: KeyCode) -> Effect {
    let Some(popup) = state.popup.take() else {
        return Effect::None;
    };
    if code == KeyCode::Esc {
        return Effect::None;
    }
    match popup {
        Popup::Actions {
            name,
            actions,
            selected,
        } => {
            return _actions(
                state,
                Menu {
                    name,
                    actions,
                    selected,
                    code,
                },
            );
        }
        Popup::Review { name, action } => {
            if matches!(code, KeyCode::Enter | KeyCode::Char('y')) {
                return Effect::Operate(Operation { name, action });
            }
            if code != KeyCode::Char('n') {
                state.popup = Some(Popup::Review { name, action });
            }
        }
        Popup::Search => {
            if code == KeyCode::Enter {
                return Effect::None;
            }
            _text(&mut state.search, code);
            state.reset_cursor();
            state.popup = Some(Popup::Search);
        }
        Popup::Export(path) => {
            _export(state, Typed { text: path, code });
        }
        Popup::Entry(entry) => {
            if code != KeyCode::Enter {
                state.popup = Some(Popup::Entry(entry));
            }
        }
        Popup::Filter { query, scope } => {
            return _filter(
                state,
                FilterInput { query, scope, code },
            );
        }
    }
    Effect::None
}

fn _export(state: &mut State, typed: Typed) {
    let Typed { mut text, code } = typed;
    if code != KeyCode::Enter {
        _text(&mut text, code);
        state.popup = Some(Popup::Export(text));
        return;
    }
    state.message =
        match journal::export(&state.entries, Path::new(&text)) {
            Ok(()) => format!("Exported {text}"),
            Err(error) => tui::error_chain(&error),
        };
}

fn _actions(state: &mut State, menu: Menu) -> Effect {
    let Menu {
        name,
        actions,
        mut selected,
        code,
    } = menu;
    match code {
        KeyCode::Up => selected = selected.saturating_sub(1),
        KeyCode::Down => {
            selected = selected
                .saturating_add(1)
                .min(actions.len().saturating_sub(1));
        }
        KeyCode::Enter => {
            if let Some(action) = actions.get(selected).copied() {
                return _choose(state, Operation { name, action });
            }
        }
        KeyCode::Char('l') => {
            state.logs();
            return Effect::None;
        }
        _ => (),
    }
    state.popup = Some(Popup::Actions {
        name,
        actions,
        selected,
    });
    Effect::None
}

// risky actions get a confirmation popup before they reach systemd
fn _choose(state: &mut State, operation: Operation) -> Effect {
    if !operation.action.review() {
        return Effect::Operate(operation);
    }
    let Operation { name, action } = operation;
    state.popup = Some(Popup::Review { name, action });
    Effect::None
}

fn _text(text: &mut String, code: KeyCode) {
    match code {
        KeyCode::Char(c) if !c.is_control() => text.push(c),
        KeyCode::Backspace => {
            text.pop();
        }
        _ => (),
    }
}

fn _filter(state: &mut State, input: FilterInput) -> Effect {
    let FilterInput {
        mut query,
        mut scope,
        code,
    } = input;
    match code {
        KeyCode::Char('b') => {
            query.boot = match query.boot.as_deref() {
                Some("0") => Some("-1".into()),
                Some("-1") => None,
                _ => Some("0".into()),
            }
        }
        KeyCode::Char('p') => {
            query.priority = match query.priority.as_deref() {
                None => Some("warning".into()),
                Some("warning") => Some("err".into()),
                _ => None,
            }
        }
        KeyCode::Char('u') => query.unit = None,
        KeyCode::Char('k') => query.kernel = !query.kernel,
        KeyCode::Char('s') => {
            scope = match scope {
                Scope::System => Scope::User,
                Scope::User => Scope::System,
            };
        }
        KeyCode::Enter => {
            if scope != state.scope {
                state.scope = scope;
                state.changes.scope = true;
                state.units.clear();
                state.reset_cursor();
            }
            state.query = query;
            state.changes.journal = true;
            return Effect::None;
        }
        _ => (),
    }
    state.popup = Some(Popup::Filter { query, scope });
    Effect::None
}
