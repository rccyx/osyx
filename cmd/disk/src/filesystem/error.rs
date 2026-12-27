use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't read the capacity of {}", path.display()))]
    Capacity { path: PathBuf, source: nix::Error },

    #[snafu(display("can't run {program}"))]
    Spawn { program: String, source: io::Error },

    #[snafu(display("{program} failed: {stderr}"))]
    Failed { program: String, stderr: String },

    #[snafu(display(
        "{program} printed output that isn't valid JSON"
    ))]
    Json {
        program: String,
        source: serde_json::Error,
    },

    #[snafu(display("findmnt found no mount holding {}", path.display()))]
    Unmounted { path: PathBuf },

    #[snafu(display("can't resolve device {}", path.display()))]
    Resolve { path: PathBuf, source: io::Error },
}
