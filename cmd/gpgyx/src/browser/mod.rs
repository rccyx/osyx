use crate::{
    config::Config,
    files,
    gpg::{self, Credentials, Gpg, Key},
};
use error::{
    DirectorySnafu, PollSnafu, UnpickedSnafu, UnselectedSnafu,
};
use picker::{Choice, Picker};
use ratatui::{
    crossterm::event::{Event, KeyCode, KeyEventKind},
    widgets::ListState,
};
use search::Search;
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    env,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::Duration,
};
use tui::{Input, Marks, Scene, Session};
use worker::{Batch, Operation, Worker};

pub use error::Error;

mod error;
mod picker;
mod screen;
mod search;
mod state;
mod view;
mod worker;

struct State {
    _directory: PathBuf,
    _entries: Vec<file_tree::Entry>,
    _search: Option<Search>,
    _cursor: ListState,
    _marked: Marks<PathBuf>,
    _config: Config,
    _keys: Vec<Key>,
    _popup: Popup,
    _task: Option<Worker>,
    _message: String,
    _error: bool,
}

enum Popup {
    Closed,
    Pick(Picker),
    Review {
        operation: Operation,
        action: &'static str,
        text: String,
        scroll: u16,
    },
    Default {
        key: Key,
        text: String,
    },
    Detail {
        title: &'static str,
        content: Detail,
        scroll: u16,
    },
}

enum Detail {
    Text(String),
    Preview(files::Preview),
}

const POLL: Duration = Duration::from_millis(60);

pub fn run() -> Result<(), Error> {
    let cancel = AtomicBool::new(false);
    let listed =
        gpg::list(&Gpg::new(Credentials::default(), &cancel));
    let mut state = State {
        _directory: env::current_dir().context(DirectorySnafu)?,
        _entries: Vec::new(),
        _search: None,
        _cursor: ListState::default(),
        _marked: Marks::default(),
        _config: Config::load()?,
        _keys: Vec::new(),
        _popup: Popup::Closed,
        _task: None,
        _message: String::new(),
        _error: false,
    };
    match listed {
        Ok(keys) => state._keys = keys,
        Err(error) => state._error(&Error::from(error)),
    }
    state.reload()?;
    if !state._error {
        state._setup();
    }
    _loop(&mut state)
}

fn _loop(state: &mut State) -> Result<(), Error> {
    let mut session = Session::open(Input::Keys)?;
    loop {
        state.tick();
        session.draw(|frame, theme| {
            let state = &mut *state;
            screen::draw(frame, Scene { state, theme });
        })?;
        let event = tui::poll_event(POLL).context(PollSnafu)?;
        let Some(Event::Key(key)) = event else {
            continue;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        if tui::is_interrupt(key) {
            return Ok(());
        }
        match state._key(key.code) {
            Ok(true) => return Ok(()),
            Ok(false) => {}
            Err(error) => state._error(&error),
        }
    }
}

impl State {
    // a missing or broken default key opens the picker right away, a
    // broken one also says why on the status line
    fn _setup(&mut self) {
        match self._config.key(&self._keys) {
            Ok(Some(_)) => return,
            Ok(None) => {}
            Err(error) => self._error(&Error::from(error)),
        }
        self._popup = Popup::Pick(Picker::setup(&self._keys));
    }

    fn _key(&mut self, key: KeyCode) -> Result<bool, Error> {
        if let Some(task) = &self._task {
            return Ok(_running(task, key));
        }
        if !matches!(self._popup, Popup::Closed) {
            self.popup_key(key)?;
            return Ok(false);
        }
        if self.search_key(key) {
            return Ok(false);
        }
        self._browse(key)
    }

    fn _browse(&mut self, key: KeyCode) -> Result<bool, Error> {
        match key {
            KeyCode::Char('q') | KeyCode::Esc => return Ok(true),
            KeyCode::Up | KeyCode::Char('k') => self._move(false),
            KeyCode::Down | KeyCode::Char('j') => self._move(true),
            KeyCode::Enter | KeyCode::Right => self.open()?,
            KeyCode::Backspace | KeyCode::Left => self._parent()?,
            KeyCode::Char(' ') => self._mark(),
            _ => self._command(key)?,
        }
        Ok(false)
    }

    fn _command(&mut self, key: KeyCode) -> Result<(), Error> {
        match key {
            KeyCode::Char('e') => {
                self._popup = Popup::Pick(Picker::encryption());
            }
            KeyCode::Char('d') => self.review_decryption()?,
            KeyCode::Char('i') => {
                self._start(Operation::Inspect(self._selection()?));
            }
            KeyCode::Char('v') => {
                self._start(Operation::View(self._selection()?));
            }
            KeyCode::Char('s') => self.choose(Choice::SigningKey),
            KeyCode::Char('V') => {
                self._start(Operation::Batch(Batch::Verify(
                    self._picks()?,
                )));
            }
            KeyCode::Char('h') => {
                let current = self._default_label();
                self._popup = Popup::Pick(Picker::home(&current));
            }
            KeyCode::Char('K') => self._start(Operation::Keys),
            KeyCode::Char('r') => self.reload()?,
            KeyCode::Char('E') if !self._message.is_empty() => {
                let text = self._message.clone();
                self._popup = _text("Last result", text);
            }
            KeyCode::Char('?') => {
                self._popup = _text("Keys", view::HELP.to_owned());
            }
            _ => {}
        }
        Ok(())
    }

    fn _move(&mut self, forward: bool) {
        let count = self.rows().len();
        tui::navigate(
            &mut self._cursor,
            tui::Movement {
                count,
                forward,
                wrap: false,
            },
        );
    }

    fn _parent(&mut self) -> Result<(), Error> {
        let Some(parent) = self._directory.parent() else {
            return Ok(());
        };
        let path = parent.to_path_buf();
        self.change(&path)
    }

    fn _mark(&mut self) {
        let Some(path) = self._selected().map(Path::to_path_buf)
        else {
            return;
        };
        self._marked.toggle(path);
        self._move(true);
    }

    fn _selected(&self) -> Option<&Path> {
        self.rows()
            .get(self._cursor.selected()?)
            .map(|entry| entry.path.as_path())
    }

    fn _selection(&self) -> Result<PathBuf, Error> {
        self._selected()
            .map(Path::to_path_buf)
            .context(UnselectedSnafu)
    }

    fn _picks(&self) -> Result<Vec<PathBuf>, Error> {
        let selected = self._selected().map(Path::to_path_buf);
        let paths = self._marked.picks(selected.as_ref());
        ensure!(!paths.is_empty(), UnpickedSnafu);
        Ok(paths)
    }

    // labels only, the reason a key is unusable shows up when it's used
    fn _default_name(&self) -> String {
        match self._config.key(&self._keys) {
            Ok(Some(key)) if key.identity.is_empty() => {
                key.fingerprint
            }
            Ok(Some(key)) => key.identity,
            Ok(None) => "Choose a key".into(),
            Err(_) => "Unavailable".into(),
        }
    }

    fn _default_label(&self) -> String {
        let saved = self._config.default_key.as_deref();
        match (self._config.key(&self._keys), saved) {
            (Ok(Some(key)), _) => key.label(),
            (Ok(None), _) | (Err(_), None) => "No default key".into(),
            (Err(_), Some(saved)) => format!("{saved} unavailable"),
        }
    }

    fn _start(&mut self, operation: Operation) {
        self._error = false;
        "Working · x cancels".clone_into(&mut self._message);
        self._task = Some(Worker::start(operation));
    }

    fn _error(&mut self, error: &Error) {
        self._error = true;
        self._message = tui::error_chain(error);
    }
}

// while a task runs, keys can only cancel it or quit
fn _running(task: &Worker, key: KeyCode) -> bool {
    match key {
        KeyCode::Char('q') => true,
        KeyCode::Esc | KeyCode::Char('x') => {
            task.stop();
            false
        }
        _ => false,
    }
}

const fn _text(title: &'static str, text: String) -> Popup {
    Popup::Detail {
        title,
        content: Detail::Text(text),
        scroll: 0,
    }
}
