use crate::system;
use snafu::Snafu;
use std::path::PathBuf;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    System { source: system::Error },

    #[snafu(display("can't scan {}", path.display()))]
    Scan {
        path: PathBuf,
        source: system::Error,
    },

    #[snafu(display("no scalable faces in {}", path.display()))]
    NoFaces { path: PathBuf },
}
