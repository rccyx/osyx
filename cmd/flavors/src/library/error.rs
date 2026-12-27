use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display(
        "{text:?} isn't a git repo, try user/repo or a full address"
    ))]
    Address { text: String },

    #[snafu(display("a flavor can't be called {name:?}"))]
    Name { name: String },

    #[snafu(display("{name} is already here, remove it first"))]
    Taken { name: String },

    #[snafu(display("there's no flavor called {name:?}"))]
    Unknown { name: String },

    #[snafu(display("{name} isn't in ~/.config/osyx"))]
    Unowned { name: String },

    #[snafu(display("there are no flavors installed"))]
    NoFlavors,

    #[snafu(display("can't download {address}"))]
    Download { address: String },

    #[snafu(display(
        "this repo has no desktop.toml, so it's not a flavor"
    ))]
    NoColors,

    #[snafu(display("can't parse {file}"))]
    Parse {
        file: &'static str,
        source: toml::de::Error,
    },

    #[snafu(display("{key} in desktop.toml isn't a color"))]
    Color { key: String },

    #[snafu(display("can't run {program}"))]
    Run {
        program: &'static str,
        source: io::Error,
    },

    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("can't write {}", path.display()))]
    Write { path: PathBuf, source: io::Error },

    #[snafu(display("can't delete {}", path.display()))]
    Delete { path: PathBuf, source: io::Error },
}
