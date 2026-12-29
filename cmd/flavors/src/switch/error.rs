use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("{path} needs to start with ~/"))]
    Target { path: String },

    #[snafu(display("can't write {}", path.display()))]
    Write { path: PathBuf, source: io::Error },

    #[snafu(display("can't lock {}", path.display()))]
    Lock { path: PathBuf, source: io::Error },

    #[snafu(display("templates.j2 writes {path} twice"))]
    Clash { path: String },

    #[snafu(display("can't fill in {path}"))]
    Render {
        path: String,
        source: minijinja::Error,
    },
}
