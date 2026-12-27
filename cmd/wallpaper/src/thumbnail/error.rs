use crate::library;
use snafu::Snafu;
use std::{io, path::PathBuf, time::SystemTimeError};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Library { source: library::Error },

    #[snafu(display("can't inspect {}", path.display()))]
    Inspect { path: PathBuf, source: io::Error },

    #[snafu(display("{} has no file URI", path.display()))]
    Uri { path: PathBuf },

    #[snafu(display("desktop thumbnail cache path is unavailable"))]
    CacheHome,

    #[snafu(display("{} has a modification time before 1970", path.display()))]
    Epoch {
        path: PathBuf,
        source: SystemTimeError,
    },

    #[snafu(display("{} has no parent directory", path.display()))]
    NoParent { path: PathBuf },

    #[snafu(display("can't create {}", path.display()))]
    CreateDir { path: PathBuf, source: io::Error },

    #[snafu(display("can't create a temporary file in {}", path.display()))]
    Temporary { path: PathBuf, source: io::Error },

    #[snafu(display("can't encode {}", path.display()))]
    Encode {
        path: PathBuf,
        source: png::EncodingError,
    },

    #[snafu(display("{} changed during thumbnail generation", path.display()))]
    Changed { path: PathBuf },

    #[snafu(display("can't save {}", path.display()))]
    Persist {
        path: PathBuf,
        source: tempfile::PersistError,
    },
}
