use snafu::Snafu;
use std::{io, path::PathBuf, process::ExitStatus};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't parse a journal entry"))]
    Parse { source: serde_json::Error },

    #[snafu(display("can't run journalctl"))]
    Run { source: io::Error },

    #[snafu(display("journalctl exited with {status}"))]
    Exit { status: ExitStatus },

    #[snafu(display("can't start the journal reader"))]
    Spawn { source: io::Error },

    #[snafu(display("the journal reader has no output"))]
    NoOutput,

    #[snafu(display("can't read journal output"))]
    Read { source: io::Error },

    #[snafu(display("can't wait for the journal reader"))]
    Wait { source: io::Error },

    #[snafu(display(
        "journalctl exited with {status}, check journal permissions"
    ))]
    Denied { status: ExitStatus },

    #[snafu(display("can't create {}", path.display()))]
    Create { path: PathBuf, source: io::Error },

    #[snafu(display("can't write {}", path.display()))]
    Write { path: PathBuf, source: io::Error },

    #[snafu(display("can't encode a journal entry for {}", path.display()))]
    Encode {
        path: PathBuf,
        source: serde_json::Error,
    },
}
