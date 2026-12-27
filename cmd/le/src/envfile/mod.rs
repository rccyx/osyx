mod error;

use adotenv::{Entry, Severity, parse};
use error::{
    InspectSnafu, InvalidNameSnafu, NoAssignmentSnafu, NotFileSnafu,
    NulSnafu, ReadSnafu, SyntaxSnafu,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
};

pub use error::Error;

pub type Bindings = BTreeMap<String, Binding>;

pub struct Selection {
    pub paths: Vec<PathBuf>,
    pub bindings: Bindings,
}

pub struct Binding {
    pub value: String,
    pub path: PathBuf,
    pub line: usize,
    pub change: Change,
}

pub enum Change {
    New,
    Replaced,
    Unchanged,
}

// later files win, so a key keeps the value from the last file setting it
pub fn load(paths: &[PathBuf]) -> Result<Bindings, Error> {
    let mut bindings = BTreeMap::new();
    for path in paths {
        bindings.extend(_load_one(path)?);
    }
    Ok(bindings)
}

impl Change {
    pub const fn label(&self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Replaced => "replace",
            Self::Unchanged => "same",
        }
    }
}

fn _load_one(path: &Path) -> Result<Bindings, Error> {
    let metadata =
        fs::metadata(path).context(InspectSnafu { path })?;
    ensure!(metadata.is_file(), NotFileSnafu { path });
    let text =
        fs::read_to_string(path).context(ReadSnafu { path })?;
    let (document, diagnostics) = parse(&text);
    // the whole file is rejected before any of it reaches the shell
    if let Some(error) = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.severity() == Severity::Error)
    {
        return SyntaxSnafu {
            path,
            line: error.line(),
            message: error.message(),
        }
        .fail();
    }
    document
        .entries()
        .map(|entry| _binding(path, &entry))
        .collect()
}

fn _binding(
    path: &Path,
    entry: &Entry,
) -> Result<(String, Binding), Error> {
    let key = entry.key();
    let line = entry.line();
    let value =
        entry.value().context(NoAssignmentSnafu { path, line })?;
    ensure!(_name(key), InvalidNameSnafu { path, line });
    ensure!(!value.contains('\0'), NulSnafu { path, line });
    let change = env::var_os(key).map_or(Change::New, |previous| {
        if previous == value {
            Change::Unchanged
        } else {
            Change::Replaced
        }
    });
    let binding = Binding {
        value: value.into(),
        path: path.to_owned(),
        line,
        change,
    };
    Ok((key.to_owned(), binding))
}

fn _name(key: &str) -> bool {
    let mut bytes = key.bytes();
    bytes.next().is_some_and(|byte| {
        byte.is_ascii_alphabetic() || byte == b'_'
    }) && bytes
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}
