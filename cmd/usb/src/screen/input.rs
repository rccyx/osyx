use super::state::{
    Action, Confirmation, Effect, FormatForm, Menu, Operation,
    PathForm, Popup, Request, Selected, State, Tab,
};
use crate::storage::{Format, Table};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

struct Press<T> {
    popup: Box<T>,
    key: KeyEvent,
}

pub fn key(state: &mut State, key: KeyEvent) -> Effect {
    if state.busy.is_some() {
        return if key.code == KeyCode::Esc || tui::is_interrupt(key) {
            Effect::Cancel
        } else {
            Effect::None
        };
    }
    if tui::is_interrupt(key) {
        return Effect::Quit;
    }
    if state.popup.is_some() {
        return _popup(state, key);
    }
    match key.code {
        KeyCode::Char('q') => return Effect::Quit,
        KeyCode::Tab
        | KeyCode::BackTab
        | KeyCode::Left
        | KeyCode::Right => state.switch(),
        KeyCode::Up | KeyCode::Char('k') => state.navigate(false),
        KeyCode::Down | KeyCode::Char('j') => state.navigate(true),
        KeyCode::Enter => state.menu(),
        KeyCode::Char('b') => return state.shortcut(Action::Browse),
        KeyCode::Char('m') => return state.shortcut(Action::Mount),
        KeyCode::Char('u') => return state.shortcut(Action::Unmount),
        KeyCode::Char('e') => return state.shortcut(Action::Eject),
        KeyCode::Char('f') => return state.shortcut(Action::Flash),
        KeyCode::Char('t') if state.tab == Tab::Devices => {
            state.tree = !state.tree;
            state.cursor.select(Some(0));
        }
        KeyCode::Char('/') => state.popup = Some(Popup::Search),
        KeyCode::Esc => {
            state.search.clear();
            state.cursor.select(Some(0));
        }
        _ => (),
    }
    Effect::None
}

impl State {
    fn _on_actions(&mut self, press: Press<Menu>) -> Effect {
        let Press {
            popup: mut menu,
            key,
        } = press;
        match key.code {
            KeyCode::Up => {
                menu.cursor = menu.cursor.saturating_sub(1);
            }
            KeyCode::Down => {
                menu.cursor = menu
                    .cursor
                    .saturating_add(1)
                    .min(menu.actions.len().saturating_sub(1));
            }
            _ => (),
        }
        let chosen = menu.actions.get(menu.cursor).copied();
        if let (KeyCode::Enter, Some(action)) = (key.code, chosen) {
            return self.action(Selected {
                target: menu.target,
                action,
            });
        }
        self.popup = Some(Popup::Actions(menu));
        Effect::None
    }

    fn _on_path(&mut self, press: Press<PathForm>) -> Effect {
        let Press {
            popup: mut form,
            key,
        } = press;
        let Some(path) = form.picker.key(key) else {
            self.popup = Some(Popup::Path(form));
            return Effect::None;
        };
        let flash = form.action == Action::Flash;
        let request = Request {
            target: form.target,
            operation: if flash {
                Operation::Flash(path)
            } else {
                Operation::Backup(path)
            },
        };
        // flashing overwrites the drive, so it needs the typed review
        if flash {
            self.review(request);
            return Effect::None;
        }
        Effect::Run(Box::new(request))
    }

    fn _on_format(&mut self, press: Press<FormatForm>) {
        let Press {
            popup: mut form,
            key,
        } = press;
        if key.code != KeyCode::Enter {
            _format(&mut form, key);
            self.popup = Some(Popup::Format(form));
            return;
        }
        let FormatForm {
            target,
            prepare,
            fs,
            table,
            label,
            ..
        } = *form;
        let label = label.value().to_owned();
        let operation = if prepare {
            Operation::Prepare { fs, table, label }
        } else {
            Operation::Format { fs, label }
        };
        self.review(Request { target, operation });
    }

    fn _on_confirm(&mut self, press: Press<Confirmation>) -> Effect {
        let Press {
            popup: mut confirm,
            key,
        } = press;
        if key.code != KeyCode::Enter {
            confirm.typed.key(key);
            self.popup = Some(Popup::Confirm(confirm));
            return Effect::None;
        }
        let typed = confirm
            .request
            .target
            .device
            .file_name()
            .is_some_and(|name| name == confirm.typed.value());
        if typed {
            return Effect::Run(Box::new(confirm.request));
        }
        self.message = "Type the exact device name to confirm".into();
        self.popup = Some(Popup::Confirm(confirm));
        Effect::None
    }

    fn _on_search(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Enter {
            return;
        }
        if self.search.key(key) {
            self.cursor.select(Some(0));
        }
        self.popup = Some(Popup::Search);
    }
}

fn _popup(state: &mut State, key: KeyEvent) -> Effect {
    let Some(popup) = state.popup.take() else {
        return Effect::None;
    };
    if key.code == KeyCode::Esc {
        return Effect::None;
    }
    match popup {
        Popup::Actions(popup) => {
            state._on_actions(Press { popup, key })
        }
        Popup::Path(popup) => state._on_path(Press { popup, key }),
        Popup::Format(popup) => {
            state._on_format(Press { popup, key });
            Effect::None
        }
        Popup::Confirm(popup) => {
            state._on_confirm(Press { popup, key })
        }
        Popup::Search => {
            state._on_search(key);
            Effect::None
        }
    }
}

fn _format(form: &mut FormatForm, key: KeyEvent) {
    let fields = if form.prepare { 3 } else { 2 };
    match key.code {
        KeyCode::Tab | KeyCode::Down => {
            form.field = form
                .field
                .saturating_add(1)
                .checked_rem(fields)
                .unwrap_or_default();
        }
        KeyCode::Up => {
            form.field = form
                .field
                .checked_sub(1)
                .unwrap_or_else(|| fields.saturating_sub(1));
        }
        KeyCode::Left | KeyCode::Right if form.field == 0 => {
            form.fs = match form.fs {
                Format::Fat32 => Format::Exfat,
                Format::Exfat => Format::Ntfs,
                Format::Ntfs => Format::Ext4,
                Format::Ext4 => Format::Fat32,
            };
        }
        KeyCode::Left | KeyCode::Right if form.field == 2 => {
            form.table = if form.table == Table::Gpt {
                Table::Mbr
            } else {
                Table::Gpt
            };
        }
        _ if form.field == 1 => {
            form.label.key(key);
        }
        _ => (),
    }
}
