use snafu::Snafu;
use std::{
    io,
    path::{PathBuf, StripPrefixError},
};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't resolve the current directory"))]
    Cwd { source: io::Error },

    #[snafu(display("can't read {}", path.display()))]
    Resolve { path: PathBuf, source: io::Error },

    #[snafu(display("{} has no parent directory", path.display()))]
    Orphan { path: PathBuf },

    #[snafu(display("{} isn't a file or directory", path.display()))]
    Kind { path: PathBuf },

    #[snafu(display("can't walk {}", path.display()))]
    Walk {
        path: PathBuf,
        source: ignore::Error,
    },

    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("{} is outside the bundle root", path.display()))]
    Outside {
        path: PathBuf,
        source: StripPrefixError,
    },

    #[snafu(display(
        "no text files found ({skipped} binary files excluded)"
    ))]
    Empty { skipped: usize },
}
