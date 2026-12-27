use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't read {}", path.display()))]
    ReadDir { path: PathBuf, source: io::Error },

    #[snafu(display("can't read an entry in {}", path.display()))]
    Entry { path: PathBuf, source: io::Error },
}
