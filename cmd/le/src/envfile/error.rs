use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't read {}", path.display()))]
    Inspect { path: PathBuf, source: io::Error },

    #[snafu(display("{} isn't a regular file", path.display()))]
    NotFile { path: PathBuf },

    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("{}:{line}: {message}", path.display()))]
    Syntax {
        path: PathBuf,
        line: usize,
        message: String,
    },

    #[snafu(display("{}:{line}: expected an assignment", path.display()))]
    NoAssignment { path: PathBuf, line: usize },

    #[snafu(display(
        "{}:{line}: invalid environment variable name",
        path.display()
    ))]
    InvalidName { path: PathBuf, line: usize },

    #[snafu(display(
        "{}:{line}: environment values can't contain NUL",
        path.display()
    ))]
    Nul { path: PathBuf, line: usize },
}
