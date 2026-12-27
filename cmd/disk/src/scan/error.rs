use crate::filesystem;
use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't read mount boundaries"))]
    Boundaries { source: filesystem::Error },

    #[snafu(display("can't open {}", path.display()))]
    Root { path: PathBuf, source: io::Error },

    #[snafu(display("can't list a directory"))]
    Walk { source: dua_core::Error },

    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("the scan returned {} without metadata", path.display()))]
    Unmeasured { path: PathBuf },

    #[snafu(display("{name} arrived before its parent directory"))]
    Orphan { name: String },
}

impl Error {
    // unreadable paths are expected on any real machine, so the TUI
    // counts them apart from failures
    pub fn denied(&self) -> bool {
        match self {
            Self::Walk { source } => {
                source.io_error().kind()
                    == io::ErrorKind::PermissionDenied
            }
            Self::Read { source, .. } => {
                source.kind() == io::ErrorKind::PermissionDenied
            }
            Self::Boundaries { .. }
            | Self::Root { .. }
            | Self::Unmeasured { .. }
            | Self::Orphan { .. } => false,
        }
    }
}
