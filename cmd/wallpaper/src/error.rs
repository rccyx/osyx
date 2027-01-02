use crate::{awww, gallery, library, portal};
use snafu::Snafu;
use std::path::PathBuf;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Gallery { source: gallery::Error },

    #[snafu(transparent)]
    Library { source: library::Error },

    #[snafu(transparent)]
    Portal { source: portal::Error },

    #[snafu(transparent)]
    Awww { source: awww::Error },

    #[snafu(display("no wallpapers in {}", path.display()))]
    Empty { path: PathBuf },
}
