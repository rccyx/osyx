use crate::app::{self, Addition, Profile};
use crate::profile::{Name, Rename};
use ::tui::{Input, Scene, Session};
use events::{Edit, Effect, Intent};
use form::Form;
use ratatui::crossterm::event::{Event, KeyEvent, KeyEventKind};
use snafu::{ResultExt, Snafu};
use state::{Details, Message, State};
use std::{io, time::Duration};
use worker::Job;
use zeroize::Zeroize;

pub use status_view::describe_status;

mod events;
mod form;
mod popup;
mod state;
mod status_view;
#[cfg(test)]
#[path = "../../tests/unit/screen.rs"]
mod tests;
mod view;
mod worker;

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(transparent)]
    Terminal { source: ::tui::Error },

    #[snafu(display("can't read terminal input"))]
    Input { source: io::Error },

    #[snafu(transparent)]
    App { source: app::Error },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Flow {
    Continue,
    Quit,
}

struct Controller {
    _session: Session,
    _state: State,
}

const POLL: Duration = Duration::from_millis(100);

const REFRESH: Duration = Duration::from_secs(5);

pub fn run() -> Result<(), Error> {
    let mut controller = Controller {
        _session: Session::open(Input::Paste)?,
        _state: State::new(),
    };
    controller._start()?;
    controller._run()
}

impl Controller {
    fn _start(&mut self) -> Result<(), Error> {
        self._state.log(Message::Info(
            "Enter connects the selected profile and s refreshes status."
                .into(),
        ));
        self._state.load_profiles(
            app::profiles().map_err(|error| state::describe(&error)),
        );
        self._recover(|controller| {
            controller._authorize()?;
            controller._state.start(Job::Refresh);
            Ok(())
        })
    }

    fn _run(&mut self) -> Result<(), Error> {
        while self._step()? == Flow::Continue {}
        Ok(())
    }

    fn _step(&mut self) -> Result<Flow, Error> {
        self._state.finish();
        if self._state.due(REFRESH) {
            self._state.start(Job::Refresh);
        }
        self._draw()?;
        let event = ::tui::poll_event(POLL).context(InputSnafu)?;
        event.map_or(Ok(Flow::Continue), |event| self._handle(event))
    }

    fn _draw(&mut self) -> Result<(), Error> {
        let state = &mut self._state;
        self._session.draw(|frame, theme| {
            view::draw(frame, Scene { state, theme });
        })?;
        Ok(())
    }

    fn _handle(&mut self, event: Event) -> Result<Flow, Error> {
        match event {
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                self._key(key)
            }
            Event::Paste(mut text) => {
                self._state.paste(&text);
                // the paste may hold a private key, you never know
                text.zeroize();
                Ok(Flow::Continue)
            }
            _ => Ok(Flow::Continue),
        }
    }

    fn _key(&mut self, key: KeyEvent) -> Result<Flow, Error> {
        match events::handle(&mut self._state, key) {
            Some(Intent::Quit) => Ok(Flow::Quit),
            Some(Intent::Act(effect)) => self._act(effect),
            None => Ok(Flow::Continue),
        }
    }

    fn _act(&mut self, effect: Effect) -> Result<Flow, Error> {
        self._recover(|controller| controller._apply(effect))?;
        Ok(Flow::Continue)
    }

    // operation failures stay on screen, a broken terminal ends the session
    fn _recover(
        &mut self,
        operation: impl FnOnce(&mut Self) -> Result<(), Error>,
    ) -> Result<(), Error> {
        match operation(self) {
            Err(Error::App { source }) => {
                self._state.fail(&source);
                Ok(())
            }
            other => other,
        }
    }

    fn _apply(&mut self, effect: Effect) -> Result<(), Error> {
        match effect {
            Effect::Connect(name) => {
                self._authorize()?;
                let profile = self._unlock(name)?;
                self._state.start(Job::Connect(profile));
                Ok(())
            }
            Effect::Disconnect => self._background(Job::Disconnect),
            Effect::Refresh => self._background(Job::Refresh),
            Effect::Inspect(name) => self._inspect(name),
            Effect::Review(name) => {
                let path = app::location(&name)?;
                self._state.form = Some(Form::remove(name, path));
                Ok(())
            }
            Effect::Edit(edit) => self._edit(edit),
        }
    }

    fn _background(&mut self, job: Job) -> Result<(), Error> {
        self._authorize()?;
        self._state.start(job);
        Ok(())
    }

    fn _inspect(&mut self, name: Name) -> Result<(), Error> {
        let profile = self._unlock(name)?;
        self._state.show_details(Details {
            name: profile.name().clone(),
            lines: profile.details(),
        });
        Ok(())
    }

    fn _edit(&mut self, edit: Edit) -> Result<(), Error> {
        match edit {
            Edit::Initialize(recipient) => {
                self._finish(|| app::initialize(&recipient))
            }
            Edit::Add(addition) => self._add(addition),
            Edit::Rename(rename) => self._rename(rename),
            Edit::Remove(name) => {
                self._state.form = None;
                self._background(Job::Remove(name))
            }
        }
    }

    // gpg verifies the new entry by decrypting it, which may prompt
    fn _add(&mut self, addition: Addition) -> Result<(), Error> {
        self._finish(|| app::add(addition))
    }

    fn _rename(&mut self, rename: Rename) -> Result<(), Error> {
        self._authorize()?;
        self._finish(|| app::rename(rename))
    }

    fn _finish(
        &mut self,
        operation: impl FnOnce() -> Result<app::Outcome, app::Error>,
    ) -> Result<(), Error> {
        let outcome = if self._unlocked() {
            operation()?
        } else {
            self._session.suspend(|| Ok::<_, Error>(operation()?))?
        };
        self._state.form = None;
        self._state.log(Message::Info(outcome.to_string()));
        self._state.load_profiles(
            app::profiles().map_err(|error| state::describe(&error)),
        );
        Ok(())
    }

    // every profile is encrypted to the one store key, so a profile that
    // decrypts without pinentry means the operation won't prompt either
    fn _unlocked(&self) -> bool {
        self._state.profiles.first().is_some_and(app::unlocked)
    }

    // leaving the alternate screen flashes the shell, so the terminal is
    // only handed over when sudo really has to ask
    fn _authorize(&mut self) -> Result<(), Error> {
        if app::authenticated() {
            return Ok(());
        }
        self._session
            .suspend(|| Ok::<_, Error>(app::authenticate()?))
    }

    fn _unlock(&mut self, name: Name) -> Result<Profile, Error> {
        if let Ok(profile) = app::prepare_cached(name.clone()) {
            return Ok(profile);
        }
        self._session
            .suspend(|| Ok::<_, Error>(app::prepare(name)?))
    }
}
