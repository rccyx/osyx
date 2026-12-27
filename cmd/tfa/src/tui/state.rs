use super::form::Form;
use crate::otp::{self, Code, Secret};
use gpg_store::{Key, Name};
use ratatui::widgets::ListState;
use std::error::Error;
use tui::Movement;

pub(super) enum Popup {
    Edit(Form),
    Remove(Name),
    Keys {
        keys: Vec<Key>,
        selection: ListState,
    },
    Initialize(Key),
    Help,
}

pub(super) struct State {
    pub visible: Vec<Name>,
    pub selection: ListState,
    pub popup: Option<Popup>,
    pub recipient: Option<String>,
    pub message: String,
    pub error: bool,
    pub filter: String,
    pub searching: bool,
    pub code: Option<Code>,
    _names: Vec<Name>,
    _secret: Option<Secret>,
    _time: Option<u64>,
}

impl State {
    pub fn new() -> Self {
        Self {
            visible: Vec::new(),
            selection: ListState::default(),
            popup: None,
            recipient: None,
            message: String::new(),
            error: false,
            filter: String::new(),
            searching: false,
            code: None,
            _names: Vec::new(),
            _secret: None,
            _time: None,
        }
    }

    pub fn selected(&self) -> Option<&Name> {
        self.visible.get(self.selection.selected()?)
    }

    pub fn load(&mut self, names: Vec<Name>) {
        self.lock();
        self._names = names;
        self.filter();
    }

    pub fn filter(&mut self) {
        self.lock();
        let query = self.filter.to_ascii_lowercase();
        self.visible = self
            ._names
            .iter()
            .filter(|name| {
                name.as_str().to_ascii_lowercase().contains(&query)
            })
            .cloned()
            .collect();
        self.selection
            .select((!self.visible.is_empty()).then_some(0));
    }

    pub fn navigate(&mut self, forward: bool) {
        let selected = self.selected().cloned();
        tui::navigate(
            &mut self.selection,
            Movement {
                count: self.visible.len(),
                forward,
                wrap: true,
            },
        );
        if self.selected() != selected.as_ref() {
            self.lock();
        }
    }

    pub fn unlock(
        &mut self,
        secret: Secret,
    ) -> Result<(), otp::Error> {
        self.lock();
        self._secret = Some(secret);
        self.refresh()
    }

    pub fn lock(&mut self) {
        self._secret = None;
        self.code = None;
        self._time = None;
    }

    // a code is computed once per second, not once per frame
    pub fn refresh(&mut self) -> Result<(), otp::Error> {
        let Some(secret) = &self._secret else {
            return Ok(());
        };
        let time = otp::now()?;
        if self._time != Some(time) {
            self.code = Some(secret.code(time)?);
            self._time = Some(time);
        }
        Ok(())
    }

    pub fn message(&mut self, result: Result<String, &dyn Error>) {
        let (message, error) = match result {
            Ok(message) => (message, false),
            Err(error) => (tui::error_chain(error), true),
        };
        self.message =
            message.chars().filter(|ch| !ch.is_control()).collect();
        self.error = error;
    }
}
