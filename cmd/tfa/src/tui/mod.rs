use crate::{
    app::{AccountInput, Accounts},
    clipboard,
};
use error::{
    KeysSnafu, LockedSnafu, NameSnafu, NoKeysSnafu, PollSnafu,
};
use events::Effect;
use form::Form;
use gpg_store::Name;
use ratatui::{
    crossterm::event::{Event, KeyEventKind},
    widgets::ListState,
};
use snafu::{OptionExt, ResultExt, ensure};
use state::{Popup, State};
use std::time::Duration;
use tui::{Input, Scene, Session};
use zeroize::Zeroizing;

mod error;
mod events;
mod form;
mod popup;
mod state;
#[cfg(test)]
#[path = "../../tests/unit/tui.rs"]
mod tests;
mod view;

pub use error::Error;

struct Controller {
    _session: Session,
    _accounts: Accounts,
    _state: State,
}

const TICK: Duration = Duration::from_millis(100);

pub fn run() -> Result<(), Error> {
    let mut controller = Controller {
        _session: Session::open(Input::Paste)?,
        _accounts: Accounts::open()?,
        _state: State::new(),
    };
    let started = if controller._accounts.initialized() {
        controller._load()
    } else {
        controller._keys()
    };
    if let Err(error) = started {
        controller._state.message(Err(&error));
    }
    while !controller._step()? {}
    Ok(())
}

impl Controller {
    // one frame, true once the user quits
    fn _step(&mut self) -> Result<bool, Error> {
        self._tick();
        self._draw()?;
        let event = tui::poll_event(TICK).context(PollSnafu)?;
        let effect = event.and_then(|event| self._event(event));
        Ok(effect.is_some_and(|effect| self._apply(effect)))
    }

    // a code that can't be computed locks the account again
    fn _tick(&mut self) {
        if let Err(error) = self._state.refresh() {
            self._state.lock();
            self._state.message(Err(&error));
        }
    }

    fn _draw(&mut self) -> Result<(), Error> {
        let state = &mut self._state;
        self._session.draw(|frame, theme| {
            view::draw(frame, Scene { state, theme });
        })?;
        Ok(())
    }

    fn _event(&mut self, event: Event) -> Option<Effect> {
        match event {
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                events::handle(&mut self._state, key)
            }
            Event::Paste(text) => {
                events::paste(
                    &mut self._state,
                    &Zeroizing::new(text),
                );
                None
            }
            _ => None,
        }
    }

    fn _apply(&mut self, effect: Effect) -> bool {
        match self._dispatch(effect) {
            Ok(quit) => quit,
            Err(error) => {
                self._state.message(Err(&error));
                false
            }
        }
    }

    fn _dispatch(&mut self, effect: Effect) -> Result<bool, Error> {
        match effect {
            Effect::Quit => {
                self._state.lock();
                return Ok(true);
            }
            Effect::Keys => self._keys()?,
            Effect::Initialize(key) => self._initialize(&key)?,
            Effect::Unlock(name) => self._unlock(&name)?,
            Effect::Copy => self._copy()?,
            Effect::Remove(name) => self._remove(&name)?,
            Effect::Save(form) => self._save(form)?,
        }
        Ok(false)
    }

    // gpg may ask for a passphrase, so it gets the terminal back
    fn _initialize(&mut self, recipient: &str) -> Result<(), Error> {
        self._session.suspend(|| {
            self._accounts.initialize(recipient).map_err(Error::from)
        })?;
        self._load()?;
        self._state.message(Ok("Store initialized".into()));
        Ok(())
    }

    fn _unlock(&mut self, name: &Name) -> Result<(), Error> {
        self._state.lock();
        let secret = self._session.suspend(|| {
            self._accounts.unlock(name).map_err(Error::from)
        })?;
        self._state.unlock(secret)?;
        self._state.message(Ok(format!("Unlocked {name}")));
        Ok(())
    }

    fn _copy(&mut self) -> Result<(), Error> {
        self._state.refresh()?;
        let code = self._state.code.as_ref().context(LockedSnafu)?;
        clipboard::copy(&code.digits)?;
        self._state.message(Ok("Copied current code".into()));
        Ok(())
    }

    fn _remove(&mut self, name: &Name) -> Result<(), Error> {
        self._state.lock();
        self._accounts.remove(name)?;
        self._load()?;
        self._state.message(Ok(format!("Removed {name}")));
        Ok(())
    }

    // a rejected form reopens with what the user typed
    fn _save(&mut self, form: Form) -> Result<(), Error> {
        let saved = self._write(&form);
        if saved.is_err() {
            self._state.popup = Some(Popup::Edit(form));
        }
        saved?;
        self._load()?;
        let message = "Account saved and encryption verified";
        self._state.message(Ok(message.into()));
        Ok(())
    }

    fn _write(&mut self, form: &Form) -> Result<(), Error> {
        let name = Name::parse(&form.name).context(NameSnafu)?;
        let account = AccountInput {
            name: &name,
            secret: form.secret.as_str(),
            replace: form.editing.is_some(),
        };
        self._session.suspend(|| {
            self._accounts.save(account).map_err(Error::from)
        })
    }

    fn _load(&mut self) -> Result<(), Error> {
        self._state.recipient = Some(self._accounts.recipient()?);
        self._state.load(self._accounts.list()?);
        Ok(())
    }

    fn _keys(&mut self) -> Result<(), Error> {
        if self._accounts.initialized() {
            let recipient = self._accounts.recipient()?;
            let message =
                format!("Store already initialized for {recipient}");
            self._state.message(Ok(message));
            return Ok(());
        }
        let keys = gpg_store::keys().context(KeysSnafu)?;
        ensure!(!keys.is_empty(), NoKeysSnafu);
        self._state.popup = Some(Popup::Keys {
            keys,
            selection: ListState::default().with_selected(Some(0)),
        });
        Ok(())
    }
}
