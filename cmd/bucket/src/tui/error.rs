use crate::{remote, transfer};
use snafu::Snafu;
use std::{io, path::PathBuf};
use tokio::task::JoinError;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Remote { source: remote::Error },

    #[snafu(transparent)]
    Plan { source: transfer::PlanError },

    #[snafu(transparent)]
    Transfer { source: transfer::Error },

    #[snafu(transparent)]
    Terminal { source: ::tui::Error },

    #[snafu(display("can't read the keyboard"))]
    Poll { source: io::Error },

    #[snafu(display("can't open the current directory"))]
    Workdir { source: io::Error },

    #[snafu(display("can't open local directory {}", path.display()))]
    Directory { path: PathBuf, source: io::Error },

    #[snafu(display("can't list {}", path.display()))]
    List { path: PathBuf, source: io::Error },

    #[snafu(display("can't read {}", path.display()))]
    Entry { path: PathBuf, source: io::Error },

    #[snafu(display("local filename isn't UTF-8: {}", path.display()))]
    Name { path: PathBuf },

    #[snafu(display("{task} worker stopped"))]
    Worker {
        task: &'static str,
        source: JoinError,
    },

    #[snafu(display("deletion applies to the remote pane"))]
    RemotePane,

    #[snafu(display("finish or cancel transfers before deleting"))]
    Transferring,

    #[snafu(display("select an object or bucket"))]
    NothingSelected,

    #[snafu(display("delete one bucket at a time"))]
    OneBucket,

    #[snafu(display("select an entry"))]
    NoEntry,

    #[snafu(display("prefix must end in /"))]
    PrefixSlash,

    #[snafu(display("open a bucket first"))]
    NoBucket,

    #[snafu(display("enter a relative folder name"))]
    RelativeFolder,

    #[snafu(display("wait for the current operation"))]
    Busy,

    #[snafu(display(
        "waiting for the current operation before quitting"
    ))]
    QuitBusy,

    #[snafu(display("a transfer queue is already running"))]
    Queued,

    #[snafu(display("open a destination bucket first"))]
    Destination,

    #[snafu(display("open a bucket, or select buckets and press d"))]
    WholeBucket,
}
