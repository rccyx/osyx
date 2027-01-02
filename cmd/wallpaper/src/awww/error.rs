use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't open {}", path.display()))]
    Open { path: PathBuf, source: io::Error },

    #[snafu(display("{} isn't a file", path.display()))]
    NotFile { path: PathBuf },

    #[snafu(display(
        "can't reach the awww daemon for this Wayland session"
    ))]
    Daemon {
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },

    #[snafu(display("can't apply {}", path.display()))]
    Apply {
        path: PathBuf,
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },

    #[snafu(display("can't start awww"))]
    Start { source: io::Error },

    #[snafu(display("awww: {stderr}"))]
    Failed { stderr: String },
}
