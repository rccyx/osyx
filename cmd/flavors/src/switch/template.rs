use super::error::{
    ClashSnafu, Error, ReadSnafu, RenderSnafu, TargetSnafu,
};
use crate::notice;
use minijinja::{
    AutoEscape, Environment, UndefinedBehavior, Value,
    syntax::SyntaxConfig,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{fs, io, path::Path};

const OPEN: &str = "{# write ";
const CLOSE: &str = "#}";

pub struct Section {
    pub path: String,
    _text: String,
}

pub struct Filled<'a> {
    pub path: &'a str,
    pub text: String,
}

// every app is in one file, each under a line that says where it goes
pub fn read(path: &Path) -> Result<Vec<Section>, Error> {
    let text = match fs::read_to_string(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            String::new()
        }
        text => text.context(ReadSnafu { path })?,
    };
    let mut sections = Vec::<Section>::new();
    for line in text.split_inclusive('\n') {
        if let Some(path) = _target(line) {
            let taken =
                sections.iter().any(|section| section.path == path);
            ensure!(!taken, ClashSnafu { path });
            sections.push(Section {
                path: path.to_owned(),
                _text: String::new(),
            });
        } else if let Some(section) = sections.last_mut() {
            section._text.push_str(line);
        }
    }
    Ok(sections)
}

// one broken app never holds back the others
pub fn skip(section: &Section, error: &Error) {
    notice::warn(&format!(
        "{} is left as it is, {}",
        section.path,
        tui::error_chain(error)
    ));
}

impl Section {
    pub fn fill(&self, blanks: &Value) -> Result<Filled<'_>, Error> {
        let path = self
            .path
            .strip_prefix("~/")
            .context(TargetSnafu { path: &self.path })?;
        // blank lines between two sections belong to neither
        let text = format!("{}\n", self._text.trim_matches('\n'));
        let text = _render(&text, blanks)
            .context(RenderSnafu { path: &self.path })?;
        Ok(Filled { path, text })
    }
}

fn _target(line: &str) -> Option<&str> {
    line.trim()
        .strip_prefix(OPEN)?
        .strip_suffix(CLOSE)
        .map(str::trim)
}

fn _render(
    text: &str,
    blanks: &Value,
) -> Result<String, minijinja::Error> {
    let mut environment = Environment::new();
    environment.set_debug(true);
    environment.set_undefined_behavior(UndefinedBehavior::Strict);
    environment.set_auto_escape_callback(|_| AutoEscape::None);
    environment.set_syntax(
        SyntaxConfig::builder()
            .keep_trailing_newline(true)
            .build()?,
    );
    environment.render_str(text, blanks.clone())
}
