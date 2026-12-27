use crate::{catalog, system};
use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    System { source: system::Error },

    #[snafu(transparent)]
    Catalog { source: catalog::Error },

    #[snafu(display("{} has no filename", path.display()))]
    NoFilename { path: PathBuf },

    #[snafu(display("can't open {}", path.display()))]
    Open { path: PathBuf, source: io::Error },

    #[snafu(display("{} isn't a regular file", path.display()))]
    NotFile { path: PathBuf },

    #[snafu(display("{} already exists", path.display()))]
    Exists { path: PathBuf },

    #[snafu(display("can't check {}", path.display()))]
    Check { path: PathBuf, source: io::Error },

    #[snafu(display("two files have the same destination"))]
    SameDestination,

    #[snafu(display("can't create {}", path.display()))]
    CreateDir { path: PathBuf, source: io::Error },

    #[snafu(display("can't stage a copy in {}", path.display()))]
    Stage { path: PathBuf, source: io::Error },

    #[snafu(display("can't copy {}", path.display()))]
    Copy { path: PathBuf, source: io::Error },

    #[snafu(display("{} changed after review", path.display()))]
    Changed { path: PathBuf },

    #[snafu(display("can't flush the copy of {}", path.display()))]
    Sync { path: PathBuf, source: io::Error },

    #[snafu(display("installed {count} files before {} failed", path.display()))]
    Persist {
        count: usize,
        path: PathBuf,
        source: io::Error,
    },

    #[snafu(display(
        "import partly completed and refreshing Fontconfig failed"
    ))]
    PartialRefresh { source: system::Error },

    #[snafu(display(
        "files installed, but Fontconfig refresh failed"
    ))]
    Refresh { source: system::Error },

    #[snafu(display(
        "files installed, but listing the refreshed catalog failed"
    ))]
    List { source: catalog::Error },

    #[snafu(display(
        "{} was installed but is missing from the Fontconfig catalog",
        path.display()
    ))]
    Missing { path: PathBuf },
}
