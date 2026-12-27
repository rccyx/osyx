use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("can't understand {}", path.display()))]
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },

    #[snafu(display("{} has no [files]", path.display()))]
    NoFiles { path: PathBuf },

    #[snafu(display(
        "{name} in {} needs a path that starts with ~/",
        path.display()
    ))]
    Target { name: String, path: PathBuf },

    #[snafu(display("can't write {}", path.display()))]
    Write { path: PathBuf, source: io::Error },

    #[snafu(display("can't lock {}", path.display()))]
    Lock { path: PathBuf, source: io::Error },

    #[snafu(display(
        "the {first} and {second} templates both write {}",
        path.display()
    ))]
    Clash {
        path: PathBuf,
        first: String,
        second: String,
    },

    #[snafu(display("can't fill in {}", path.display()))]
    Render {
        path: PathBuf,
        source: minijinja::Error,
    },
}
