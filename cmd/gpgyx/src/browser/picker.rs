use super::{
    Error, Popup, State,
    error::{RecipientSnafu, SelectionSnafu},
    view,
    worker::Operation,
};
use crate::gpg::Key;
use ratatui::{crossterm::event::KeyCode, widgets::ListState};
use snafu::{OptionExt, ensure};
use std::mem;
use tui::Marks;

#[derive(Clone)]
pub enum Choice {
    DefaultKey,
    OtherKeys,
    Passphrase,
    Recipient(Key),
    RecipientGroup(Vec<Key>),
    SetDefault,
    DefaultCandidate(Key),
    SigningKey,
    SignWith(Key),
    Keyring,
    Browse,
}

pub struct Row {
    pub label: String,
    _choice: Choice,
}

pub struct Picker {
    pub title: &'static str,
    pub subtitle: String,
    pub cursor: ListState,
    pub query: String,
    pub marked: Marks<usize>,
    _rows: Vec<Row>,
    _multiple: bool,
    _search: bool,
}

struct PickerRows {
    _rows: Vec<Row>,
    _multiple: bool,
    _search: bool,
}

impl Picker {
    pub fn encryption() -> Self {
        Self::_new(
            "Encrypt",
            PickerRows {
                _rows: vec![
                    _row("Default key".into(), Choice::DefaultKey),
                    _row("Other keys".into(), Choice::OtherKeys),
                    _row("Passphrase".into(), Choice::Passphrase),
                ],
                _multiple: false,
                _search: false,
            },
        )
    }

    pub fn home(current: &str) -> Self {
        Self::_new(
            "Home",
            PickerRows {
                _rows: vec![
                    _row(
                        format!("Default key · {current}"),
                        Choice::SetDefault,
                    ),
                    _row("Keyring".into(), Choice::Keyring),
                ],
                _multiple: false,
                _search: false,
            },
        )
    }

    pub fn setup(keys: &[Key]) -> Self {
        let mut picker = Self::keys(keys, &Choice::SetDefault);
        picker.title = "Set up default key";
        let count = picker._rows.len();
        if count == 0 {
            picker.subtitle = concat!(
                "No usable private encryption key found. ",
                "File passphrase mode is available."
            )
            .into();
            picker._rows.push(_row(
                "Open file browser".into(),
                Choice::Browse,
            ));
            picker.cursor.select_first();
            picker._search = false;
            return picker;
        }
        let noun = if count == 1 { "key" } else { "keys" };
        picker.subtitle = format!(
            "Found {count} usable encryption {noun}. \
             Choose the key you want to use by default."
        );
        picker
    }

    pub const fn searchable(&self) -> bool {
        self._search
    }

    pub fn keys(keys: &[Key], choice: &Choice) -> Self {
        let rows = keys
            .iter()
            .filter_map(|key| {
                Some(_row(key.label(), _offer(key, choice)?))
            })
            .collect();
        let title = match choice {
            Choice::SetDefault => "Choose default key",
            Choice::SigningKey => "Choose signing key",
            _ => "Choose recipient keys",
        };
        Self::_new(
            title,
            PickerRows {
                _rows: rows,
                _multiple: matches!(choice, Choice::OtherKeys),
                _search: true,
            },
        )
    }

    pub fn visible(&self) -> impl Iterator<Item = (usize, &Row)> {
        let query = self.query.to_lowercase();
        self._rows.iter().enumerate().filter(move |(_, row)| {
            row.label.to_lowercase().contains(&query)
        })
    }

    pub fn key_at(&self, index: usize) -> Option<&Key> {
        match &self._rows.get(index)?._choice {
            Choice::Recipient(key)
            | Choice::DefaultCandidate(key)
            | Choice::SignWith(key) => Some(key),
            _ => None,
        }
    }

    pub fn key(
        &mut self,
        key: KeyCode,
    ) -> Result<Option<Choice>, Error> {
        let selected = self
            .cursor
            .selected()
            .and_then(|index| self.visible().nth(index))
            .map(|(index, _)| index);
        match key {
            KeyCode::Enter if self._multiple => {
                return self._group(selected).map(Some);
            }
            KeyCode::Enter => {
                let row =
                    selected.and_then(|index| self._rows.get(index));
                let row = row.context(SelectionSnafu)?;
                return Ok(Some(row._choice.clone()));
            }
            KeyCode::Up | KeyCode::Down => {
                let count = self.visible().count();
                let movement = tui::Movement {
                    count,
                    forward: key == KeyCode::Down,
                    wrap: false,
                };
                tui::navigate(&mut self.cursor, movement);
            }
            KeyCode::Char(' ') if self._multiple => {
                self._toggle(selected);
            }
            KeyCode::Char(ch) if self._search => {
                self.query.push(ch);
                self.cursor.select_first();
            }
            KeyCode::Backspace if self._search => {
                self.query.pop();
                self.cursor.select_first();
            }
            _ => {}
        }
        Ok(None)
    }

    pub const fn footer(&self) -> &'static str {
        if self._multiple {
            "Type to filter · Space marks · Enter selects · Esc back"
        } else if self._search {
            "Type to filter · Enter selects · Esc back"
        } else {
            "Enter selects · Esc back"
        }
    }

    fn _toggle(&mut self, selected: Option<usize>) {
        if let Some(index) = selected {
            self.marked.toggle(index);
        }
    }

    // the marked rows, or the cursor row when nothing is marked
    fn _group(
        &self,
        selected: Option<usize>,
    ) -> Result<Choice, Error> {
        let keys = self
            .marked
            .picks(selected.as_ref())
            .into_iter()
            .filter_map(|index| {
                match &self._rows.get(index)?._choice {
                    Choice::Recipient(key) => Some(key.clone()),
                    _ => None,
                }
            })
            .collect::<Vec<_>>();
        ensure!(!keys.is_empty(), RecipientSnafu);
        Ok(Choice::RecipientGroup(keys))
    }

    fn _new(title: &'static str, rows: PickerRows) -> Self {
        let PickerRows {
            _rows: rows,
            _multiple: multiple,
            _search: search,
        } = rows;
        let cursor = ListState::default()
            .with_selected((!rows.is_empty()).then_some(0));
        Self {
            title,
            subtitle: String::new(),
            cursor,
            query: String::new(),
            marked: Marks::default(),
            _rows: rows,
            _multiple: multiple,
            _search: search,
        }
    }
}

impl State {
    pub(super) fn popup_key(
        &mut self,
        key: KeyCode,
    ) -> Result<(), Error> {
        if key == KeyCode::Esc {
            self._popup = Popup::Closed;
            return Ok(());
        }
        match &mut self._popup {
            Popup::Pick(picker) => {
                let choice = picker.key(key)?;
                self._picked(choice);
            }
            Popup::Review { scroll, .. }
            | Popup::Detail { scroll, .. }
                if key != KeyCode::Enter =>
            {
                view::scroll(scroll, key);
            }
            Popup::Review { .. } | Popup::Default { .. }
                if key == KeyCode::Enter =>
            {
                self._confirm();
            }
            _ => {}
        }
        Ok(())
    }

    fn _picked(&mut self, choice: Option<Choice>) {
        let Some(choice) = choice else { return };
        self._popup = Popup::Closed;
        self.choose(choice);
    }

    fn _confirm(&mut self) {
        match mem::replace(&mut self._popup, Popup::Closed) {
            Popup::Review { operation, .. } => self._start(operation),
            Popup::Default { key, .. } => {
                self._start(Operation::Default(key.fingerprint));
            }
            popup @ (Popup::Closed
            | Popup::Pick(_)
            | Popup::Detail { .. }) => self._popup = popup,
        }
    }
}

// which choice a key offers in a key picker, if any
fn _offer(key: &Key, choice: &Choice) -> Option<Choice> {
    match choice {
        Choice::OtherKeys if key.encryption() => {
            Some(Choice::Recipient(key.clone()))
        }
        Choice::SetDefault if key.decrypt() => {
            Some(Choice::DefaultCandidate(key.clone()))
        }
        Choice::SigningKey if key.sign_local() => {
            Some(Choice::SignWith(key.clone()))
        }
        _ => None,
    }
}

const fn _row(label: String, choice: Choice) -> Row {
    Row {
        label,
        _choice: choice,
    }
}
