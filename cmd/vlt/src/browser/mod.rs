mod dialog;
mod import;
mod pane;
mod state;
mod view;

use crate::{
    editor,
    error::{Error, InputSnafu, Result},
    store::Vlt,
};
use dialog::PopupKey;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind,
};
use snafu::ResultExt;
use state::{Action, Focus, Form, Input, Pick, Popup, State};
use std::time::Duration;
use tui::{Movement, Scene, Session};

struct Browser<'a> {
    vlt: &'a Vlt,
    session: Session,
    state: State<'a>,
    import: Option<import::Job>,
}

pub fn run(vlt: &Vlt) -> Result<()> {
    let state = State::open(vlt)?;
    Browser {
        vlt,
        session: Session::open(tui::Input::Paste)?,
        state,
        import: None,
    }
    ._run()
}

impl Browser<'_> {
    fn _run(&mut self) -> Result<()> {
        while !self._step()? {}
        Ok(())
    }

    fn _step(&mut self) -> Result<bool> {
        self._poll_import();
        let state = &mut self.state;
        self.session.draw(|frame, theme| {
            view::draw(frame, Scene { state, theme });
        })?;
        let event = tui::poll_event(Duration::from_millis(100))
            .context(InputSnafu)?;
        match event {
            Some(Event::Key(key))
                if key.kind == KeyEventKind::Press =>
            {
                self._recover(key)
            }
            Some(Event::Paste(text)) => {
                self._paste(&text);
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    fn _paste(&mut self, text: &str) {
        if let Some(Popup::Input(form)) = &mut self.state.popup {
            tui::append_paste(&mut form.value, text);
        }
    }

    fn _recover(&mut self, key: KeyEvent) -> Result<bool> {
        match self._key(key) {
            Err(error @ Error::Terminal { .. }) => Err(error),
            Err(error) => {
                self.state.fail(&error);
                Ok(false)
            }
            other => other,
        }
    }

    fn _key(&mut self, key: KeyEvent) -> Result<bool> {
        if self.import.is_some() {
            self._import_key(key);
            return Ok(false);
        }
        if tui::is_interrupt(key) {
            return Ok(true);
        }
        if let Some(popup) = self.state.popup.take() {
            self._popup(PopupKey {
                popup,
                code: key.code,
            })?;
            return Ok(false);
        }
        match key.code {
            KeyCode::Tab | KeyCode::BackTab => {
                self.state.cycle(key.code == KeyCode::Tab);
            }
            KeyCode::Esc if self.state.picker.is_some() => {
                self.state.close_picker();
            }
            KeyCode::Esc if self.state.focus == Focus::Actions => {
                self.state.focus = Focus::Main;
            }
            _ if self.state.focus == Focus::Actions => {
                return self._menu(key.code);
            }
            _ => self._browse(key.code)?,
        }
        Ok(false)
    }

    fn _import_key(&mut self, key: KeyEvent) {
        if (key.code == KeyCode::Esc || tui::is_interrupt(key))
            && let Some(import) = &self.import
        {
            import.cancel();
            self.state.status("Cancelling import…".into());
        }
    }

    fn _menu(&mut self, key: KeyCode) -> Result<bool> {
        let actions = self.state.action_list();
        let action = self
            .state
            .actions
            .selected()
            .and_then(|index| actions.get(index));
        match (key, action) {
            (KeyCode::Up | KeyCode::Down, _) => tui::navigate(
                &mut self.state.actions,
                Movement {
                    count: actions.len(),
                    forward: key == KeyCode::Down,
                    wrap: true,
                },
            ),
            (KeyCode::Left, _) => self.state.focus = Focus::Main,
            (KeyCode::Enter | KeyCode::Right, Some(action)) => {
                return self._action(*action);
            }
            _ => (),
        }
        Ok(false)
    }

    fn _browse(&mut self, key: KeyCode) -> Result<()> {
        let can_mark = self.state.can_mark();
        let Some(pane) = self.state.pane() else {
            return Ok(());
        };
        match key {
            KeyCode::Up | KeyCode::Down => {
                pane.navigate(key == KeyCode::Down);
            }
            KeyCode::Left => pane.parent()?,
            KeyCode::Char(' ') if can_mark => pane.mark(),
            KeyCode::Enter | KeyCode::Right => self._open()?,
            _ => (),
        }
        Ok(())
    }

    fn _open(&mut self) -> Result<()> {
        let picking = self.state.picker.is_some();
        let can_mark = self.state.can_mark();
        let Some(pane) = self.state.pane() else {
            return Ok(());
        };
        let selected = pane.selected().cloned();
        match selected {
            Some(entry) if entry.directory => pane.enter(entry.path),
            Some(_) if picking && can_mark => {
                pane.select_file();
                Ok(())
            }
            Some(_) if picking => Ok(()),
            Some(entry) => self._edit(editor::Request {
                path: &entry.path,
                create: false,
            }),
            None => {
                self.state.focus = Focus::Actions;
                Ok(())
            }
        }
    }

    fn _edit(&mut self, request: editor::Request<'_>) -> Result<()> {
        self.session.suspend(|| editor::launch(self.vlt, request))?;
        self.state.main.reload()
    }

    fn _action(&mut self, action: Action) -> Result<bool> {
        match action {
            Action::NewFile => self._form(Form {
                kind: Input::NewFile,
                value: String::new(),
            }),
            Action::NewDirectory => self._form(Form {
                kind: Input::NewDirectory,
                value: String::new(),
            }),
            Action::Search => self._form(Form {
                kind: Input::Search,
                value: self
                    .state
                    .main
                    .query
                    .clone()
                    .unwrap_or_default(),
            }),
            Action::Rename => self._rename_form()?,
            Action::Delete => self._delete_review()?,
            Action::Import => self.state.pick(Pick::Import)?,
            Action::Export => self.state.pick(Pick::Export)?,
            Action::Move => self.state.pick(Pick::Move)?,
            Action::Review => {
                self.state.ask(self.state.review_transfer()?);
            }
            Action::Cancel => self.state.close_picker(),
            Action::Quit => return Ok(true),
        }
        Ok(false)
    }
}
