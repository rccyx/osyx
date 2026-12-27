use super::events::Edit;
use crate::{
    app::Addition,
    profile::{InvalidName, Name, Rename, Source},
};
use snafu::{Snafu, ensure};
use std::{env, path::PathBuf};
use zeroize::Zeroizing;

pub(super) enum Kind {
    Initialize(String),
    Add(Draft),
    Rename { from: Name, to: String },
    Remove(Removal),
}

pub(super) struct Draft {
    name: String,
    config: Config,
    focus: Focus,
}

pub(super) enum Config {
    Path(String),
    Pasted(Zeroizing<Vec<u8>>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    Name,
    Config,
}

pub(super) struct Removal {
    pub name: Name,
    pub path: PathBuf,
    pub confirmed: bool,
}

pub(super) struct Field {
    pub label: &'static str,
    pub value: String,
    pub focused: bool,
}

pub(super) struct Form {
    pub kind: Kind,
    pub error: Option<String>,
}

#[derive(Debug, Snafu)]
pub(super) enum Error {
    #[snafu(transparent)]
    Name { source: InvalidName },

    #[snafu(display(
        "enter the full fingerprint of your GPG secret key"
    ))]
    Recipient,

    #[snafu(display(
        "enter a configuration file path or paste the configuration"
    ))]
    Config,
}

impl Form {
    pub const fn initialize() -> Self {
        Self::_new(Kind::Initialize(String::new()))
    }

    pub const fn add() -> Self {
        Self::_new(Kind::Add(Draft {
            name: String::new(),
            config: Config::Path(String::new()),
            focus: Focus::Name,
        }))
    }

    pub fn rename(from: Name) -> Self {
        let to = from.as_str().to_owned();
        Self::_new(Kind::Rename { from, to })
    }

    pub const fn remove(name: Name, path: PathBuf) -> Self {
        Self::_new(Kind::Remove(Removal {
            name,
            path,
            confirmed: false,
        }))
    }

    pub const fn title(&self) -> &'static str {
        match self.kind {
            Kind::Initialize(_) => " Initialize store ",
            Kind::Add(_) => " Add profile ",
            Kind::Rename { .. } => " Rename profile ",
            Kind::Remove(_) => " Remove profile ",
        }
    }

    pub fn fields(&self) -> Vec<Field> {
        match &self.kind {
            Kind::Initialize(recipient) => {
                vec![_field("GPG fingerprint", recipient)]
            }
            Kind::Add(draft) => draft.fields(),
            Kind::Rename { to, .. } => vec![_field("New name", to)],
            Kind::Remove(_) => Vec::new(),
        }
    }

    pub fn type_char(&mut self, ch: char) {
        if let Some(value) = self._input() {
            value.push(ch);
        }
    }

    pub fn paste(&mut self, text: &str) {
        if let Kind::Add(draft) = &mut self.kind
            && draft.focus == Focus::Config
            && text.contains(['\n', '\r'])
        {
            draft.config = Config::Pasted(_normalize(text));
            return;
        }
        if let Some(value) = self._input() {
            ::tui::append_paste(value, text);
        }
    }

    pub fn backspace(&mut self) {
        if let Kind::Add(draft) = &mut self.kind
            && draft.focus == Focus::Config
            && matches!(draft.config, Config::Pasted(_))
        {
            draft.config = Config::Path(String::new());
            return;
        }
        if let Some(value) = self._input() {
            value.pop();
        }
    }

    pub const fn next(&mut self) {
        if let Kind::Add(draft) = &mut self.kind {
            draft.focus = match draft.focus {
                Focus::Name => Focus::Config,
                Focus::Config => Focus::Name,
            };
        }
    }

    pub fn submit(&self) -> Result<Edit, Error> {
        match &self.kind {
            Kind::Initialize(recipient) => {
                let recipient = recipient.trim();
                ensure!(!recipient.is_empty(), RecipientSnafu);
                Ok(Edit::Initialize(recipient.to_owned()))
            }
            Kind::Add(draft) => draft.submit().map(Edit::Add),
            Kind::Rename { from, to } => Ok(Edit::Rename(Rename {
                from: from.clone(),
                to: Name::parse(to.trim())?,
            })),
            Kind::Remove(removal) => {
                Ok(Edit::Remove(removal.name.clone()))
            }
        }
    }

    pub fn confirm(&mut self) -> Option<Edit> {
        let Kind::Remove(removal) = &mut self.kind else {
            return None;
        };
        if removal.confirmed {
            return Some(Edit::Remove(removal.name.clone()));
        }
        removal.confirmed = true;
        None
    }

    const fn _new(kind: Kind) -> Self {
        Self { kind, error: None }
    }

    // a pasted config isn't editable text, so it takes no keystrokes
    const fn _input(&mut self) -> Option<&mut String> {
        match &mut self.kind {
            Kind::Initialize(value)
            | Kind::Rename { to: value, .. } => Some(value),
            Kind::Add(draft) => {
                match (draft.focus, &mut draft.config) {
                    (Focus::Name, _) => Some(&mut draft.name),
                    (Focus::Config, Config::Path(path)) => Some(path),
                    (Focus::Config, Config::Pasted(_)) => None,
                }
            }
            Kind::Remove(_) => None,
        }
    }
}

impl Draft {
    fn fields(&self) -> Vec<Field> {
        let config = match &self.config {
            Config::Path(path) => Field {
                label: "Configuration file path, or paste the config",
                value: path.clone(),
                focused: self.focus == Focus::Config,
            },
            Config::Pasted(config) => Field {
                label: "Pasted configuration (Backspace clears)",
                value: _summary(config),
                focused: self.focus == Focus::Config,
            },
        };
        vec![
            Field {
                label: "Profile name",
                value: self.name.clone(),
                focused: self.focus == Focus::Name,
            },
            config,
        ]
    }

    fn submit(&self) -> Result<Addition, Error> {
        let name = Name::parse(self.name.trim())?;
        let source = match &self.config {
            Config::Pasted(config) => Source::Pasted(config.clone()),
            Config::Path(path) => {
                let path = path.trim();
                ensure!(!path.is_empty(), ConfigSnafu);
                Source::File(_expand(path))
            }
        };
        Ok(Addition { name, source })
    }
}

fn _field(label: &'static str, value: &str) -> Field {
    Field {
        label,
        value: value.to_owned(),
        focused: true,
    }
}

// terminals send pasted line breaks as CR or CRLF
fn _normalize(text: &str) -> Zeroizing<Vec<u8>> {
    let mut config = Zeroizing::new(Vec::with_capacity(text.len()));
    let mut bytes = text.bytes().peekable();
    while let Some(byte) = bytes.next() {
        if byte != b'\r' {
            config.push(byte);
            continue;
        }
        bytes.next_if_eq(&b'\n');
        config.push(b'\n');
    }
    config
}

fn _summary(config: &[u8]) -> String {
    let lines = config
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
        .count();
    format!("{lines} lines, {} bytes", config.len())
}

// the shell isn't there to expand ~ in a typed path
fn _expand(path: &str) -> PathBuf {
    path.strip_prefix("~/")
        .zip(env::var_os("HOME"))
        .map_or_else(
            || PathBuf::from(path),
            |(rest, home)| PathBuf::from(home).join(rest),
        )
}
