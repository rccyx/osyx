use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Terminal { source: ::tui::Error },

    #[snafu(display("can't open {}", path.display()))]
    Open { path: PathBuf, source: io::Error },

    #[snafu(display("{} isn't a directory", path.display()))]
    Directory { path: PathBuf },

    #[snafu(display("can't read the keyboard"))]
    Poll { source: io::Error },

    #[snafu(display("can't run sudo"))]
    Sudo { source: io::Error },

    #[snafu(display("sudo didn't grant SMART access"))]
    Refused,
}
