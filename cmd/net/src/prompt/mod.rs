use error::{
    ControlSnafu, ExpiredSnafu, NameRequiredSnafu, OversizedSnafu,
    PasswordRequiredSnafu,
};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use snafu::ensure;
use tokio::sync::oneshot;
use zeroize::{Zeroize as _, Zeroizing};

pub use error::Error;

mod error;

pub struct Answer {
    pub username: String,
    pub password: Zeroizing<String>,
}

pub struct Prompt {
    pub title: String,
    pub username: bool,
    pub reply: oneshot::Sender<Answer>,
}

pub struct Fields {
    pub name: String,
    pub secret: Zeroizing<String>,
    pub name_required: bool,
    pub secret_required: bool,
    pub secret_focused: bool,
}

const LIMIT: usize = 4096;

impl Prompt {
    pub fn answer(self, fields: Fields) -> Result<(), Error> {
        let answer = Answer {
            username: fields.name,
            password: fields.secret,
        };
        // a refused send hands the answer back, and dropping it zeroizes
        // the password, so there's nothing left to clean up
        ensure!(self.reply.send(answer).is_ok(), ExpiredSnafu);
        Ok(())
    }
}

impl Fields {
    pub fn new(name_required: bool, secret_required: bool) -> Self {
        Self {
            name: String::new(),
            secret: Zeroizing::new(String::new()),
            name_required,
            secret_required,
            secret_focused: !name_required,
        }
    }

    pub fn key(&mut self, key: KeyEvent) {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Tab | KeyCode::BackTab
                if self.name_required && self.secret_required =>
            {
                self.secret_focused = !self.secret_focused;
            }
            KeyCode::Backspace => {
                self._selected().pop();
            }
            KeyCode::Char('u') if control => self._clear(),
            KeyCode::Char(ch)
                if !ch.is_control()
                    && !key.modifiers.intersects(
                        KeyModifiers::CONTROL | KeyModifiers::ALT,
                    ) =>
            {
                self._push(ch);
            }
            _ => (),
        }
    }

    pub fn paste(&mut self, text: &str) -> Result<(), Error> {
        ensure!(!text.chars().any(char::is_control), ControlSnafu);
        let value = self._selected();
        ensure!(
            value.len().saturating_add(text.len()) <= LIMIT,
            OversizedSnafu { limit: LIMIT }
        );
        value.push_str(text);
        Ok(())
    }

    pub fn validate(&self) -> Result<(), Error> {
        ensure!(
            !self.name_required || !self.name.is_empty(),
            NameRequiredSnafu
        );
        ensure!(
            !self.secret_required || !self.secret.is_empty(),
            PasswordRequiredSnafu
        );
        Ok(())
    }

    const fn _secret_selected(&self) -> bool {
        self.secret_required && self.secret_focused
    }

    fn _selected(&mut self) -> &mut String {
        if self._secret_selected() {
            &mut self.secret
        } else {
            &mut self.name
        }
    }

    fn _clear(&mut self) {
        if self._secret_selected() {
            self.secret.zeroize();
        } else {
            self.name.clear();
        }
    }

    fn _push(&mut self, ch: char) {
        let value = self._selected();
        if value.len().saturating_add(ch.len_utf8()) <= LIMIT {
            value.push(ch);
        }
    }
}
