use nix::errno::Errno;
use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display(
        "set XDG_STATE_HOME or HOME to locate the queue"
    ))]
    State,

    #[snafu(display("can't create {}", path.display()))]
    Directory { path: PathBuf, source: io::Error },

    #[snafu(display("can't restrict access to {}", path.display()))]
    Permissions { path: PathBuf, source: io::Error },

    #[snafu(display("can't open {}", path.display()))]
    File { path: PathBuf, source: io::Error },

    #[snafu(display("can't open {}", path.display()))]
    Database {
        path: PathBuf,
        source: rusqlite::Error,
    },

    #[snafu(display("can't {step}"))]
    Setup {
        step: &'static str,
        source: rusqlite::Error,
    },

    #[snafu(display("can't take the reminder service lock"))]
    Lock { source: Errno },

    #[snafu(display("can't save the reminder"))]
    Save { source: rusqlite::Error },

    #[snafu(display("can't update reminder #{id}"))]
    Update { id: i64, source: rusqlite::Error },

    #[snafu(display("reminder #{id} changed since it was selected"))]
    Stale { id: i64 },

    #[snafu(display("can't read the reminders"))]
    Query { source: rusqlite::Error },

    #[snafu(display("can't record the delivery"))]
    Transaction { source: rusqlite::Error },

    #[snafu(display("can't record delivery for reminder #{id}"))]
    Record { id: i64, source: rusqlite::Error },

    #[snafu(display("enter a reminder message"))]
    Blank,

    #[snafu(display("use a single line for the reminder message"))]
    Multiline,
}
