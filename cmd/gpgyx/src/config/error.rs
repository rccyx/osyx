use crate::gpg;
use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display(
        "HOME is unset, so there's no config directory"
    ))]
    Home,

    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("{} isn't valid gpgyx config", path.display()))]
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },

    #[snafu(display("can't write {}", path.display()))]
    Write { path: PathBuf, source: io::Error },

    #[snafu(transparent)]
    Gpg { source: gpg::Error },
}
