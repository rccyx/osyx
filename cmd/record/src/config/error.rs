use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display(
        "HOME is unset, so there's no recording directory"
    ))]
    Home,

    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("{} isn't valid record config", path.display()))]
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },

    #[snafu(display(
        "output_dir {value} must be absolute or start with ~/"
    ))]
    Relative { value: String },

    #[snafu(display("can't create {}", path.display()))]
    Create { path: PathBuf, source: io::Error },

    #[snafu(display("can't read the local time"))]
    Clock {
        source: time::error::IndeterminateOffset,
    },

    #[snafu(display("can't format the recording timestamp"))]
    Timestamp { source: time::error::Format },

    #[snafu(display("recording already exists: {}", path.display()))]
    Exists { path: PathBuf },
}
