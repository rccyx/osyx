use crate::{remote, transfer, tui};
use snafu::Snafu;
use std::io;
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
    Tui { source: tui::Error },

    #[snafu(display("can't write to stdout"))]
    Stdout { source: io::Error },

    #[snafu(display("can't write transfer progress"))]
    Stderr { source: io::Error },

    #[snafu(display("can't listen for Ctrl+C"))]
    Signal { source: io::Error },

    #[snafu(display("the transfer worker stopped"))]
    Worker { source: JoinError },

    #[snafu(display("transfer cancelled"))]
    Declined,

    #[snafu(display("deletion cancelled"))]
    Kept,

    #[snafu(display(
        "confirmation requires a terminal, use bucket interactively"
    ))]
    NoTerminal,

    #[snafu(display("can't read the confirmation"))]
    Prompt { source: io::Error },
}
