mod error;
mod fontconfig;
mod rule;

use crate::{catalog::Face, system};
use error::{
    EncodingSnafu, GtkChangedSnafu, GtkReadBackSnafu, ReadSnafu,
};
use snafu::{ResultExt, ensure};
use std::{fs, io, path::PathBuf, process::Command};

pub use error::Error;

#[derive(Clone, Copy)]
pub enum Target {
    Gtk,
    Sans,
    Serif,
    Mono,
}

pub struct Plan {
    pub review: String,
    _change: Change,
}

enum Change {
    Gtk { value: String, before: String },
    Fontconfig(fontconfig::Plan),
}

#[derive(Clone, Copy)]
pub struct FontSetting<'a> {
    pub face: &'a Face,
    pub target: Target,
    pub points: u16,
}

const SCHEMA: &str = "org.gnome.desktop.interface";

const KEY: &str = "font-name";

const GTK_FILES: [&str; 2] =
    ["gtk-3.0/settings.ini", "gtk-4.0/settings.ini"];

pub fn read() -> Vec<String> {
    let mut lines = vec![_line("GTK · GSettings", _gtk())];
    lines.extend(GTK_FILES.map(|name| _line(name, _ini_font(name))));
    lines.extend(
        [Target::Sans, Target::Serif, Target::Mono]
            .into_iter()
            .flat_map(|target| {
                fontconfig::sizes(target)
                    .map(move |size| (target, size))
            })
            .map(|(target, size)| {
                let label = format!("{} · {size} pt", target.label());
                let value = fontconfig::resolve(target, size)
                    .map(|face| face.label());
                _line(&label, value)
            }),
    );
    lines
}

impl Target {
    pub const ALL: [Self; 4] =
        [Self::Gtk, Self::Sans, Self::Serif, Self::Mono];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Gtk => "GTK interface",
            Self::Sans => "sans-serif",
            Self::Serif => "serif",
            Self::Mono => "monospace",
        }
    }
}

impl Plan {
    pub fn prepare(setting: FontSetting<'_>) -> Result<Self, Error> {
        let FontSetting {
            face,
            target,
            points,
        } = setting;
        if matches!(target, Target::Gtk) {
            let value = face.description(points);
            let before = _gtk()?;
            return Ok(Self {
                review: format!(
                    "GSettings  {SCHEMA} {KEY}\n{before} → {value}"
                ),
                _change: Change::Gtk { value, before },
            });
        }
        let plan = fontconfig::Plan::prepare(target, &face.family)?;
        Ok(Self {
            review: plan.review(),
            _change: Change::Fontconfig(plan),
        })
    }

    pub fn apply(self) -> Result<String, Error> {
        match self._change {
            Change::Gtk { value, before } => {
                _apply_gtk(&value, &before)
            }
            Change::Fontconfig(plan) => plan.apply(),
        }
    }
}

fn _gtk() -> Result<String, Error> {
    let bytes = system::output(
        Command::new("gsettings").args(["get", SCHEMA, KEY]),
    )?;
    let text = String::from_utf8(bytes).context(EncodingSnafu)?;
    Ok(text.trim().to_owned())
}

// gsettings may print the value back with either quote style
fn _apply_gtk(value: &str, before: &str) -> Result<String, Error> {
    ensure!(_gtk()? == before, GtkChangedSnafu);
    let literal = _variant(value, '\'');
    system::output(
        Command::new("gsettings")
            .args(["set", SCHEMA, KEY, &literal]),
    )?;
    let actual = _gtk()?;
    ensure!(
        actual == literal || actual == _variant(value, '"'),
        GtkReadBackSnafu { actual }
    );
    Ok(format!("GTK interface → {value}"))
}

fn _variant(value: &str, quote: char) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace(quote, &format!("\\{quote}"));
    format!("{quote}{escaped}{quote}")
}

fn _ini_font(name: &str) -> Result<String, Error> {
    let path = _config()?.join(name);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok("file absent".into());
        }
        Err(error) => return Err(error).context(ReadSnafu { path }),
    };
    Ok(_ini_value(&text).unwrap_or("unset").to_owned())
}

// the last gtk-font-name inside [Settings] wins, like GTK reads it
fn _ini_value(text: &str) -> Option<&str> {
    let mut section = false;
    let mut value = None;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            section = line == "[Settings]";
        }
        if let Some((key, candidate)) = line.split_once('=')
            && section
            && key.trim() == "gtk-font-name"
        {
            value = Some(candidate.trim());
        }
    }
    value
}

fn _config() -> Result<PathBuf, system::Error> {
    system::xdg("XDG_CONFIG_HOME", ".config")
}

fn _line(label: &str, value: Result<String, Error>) -> String {
    match value {
        Ok(value) => format!("{label}  {value}"),
        Err(error) => {
            format!(
                "{label}  unavailable · {}",
                tui::error_chain(&error)
            )
        }
    }
}
