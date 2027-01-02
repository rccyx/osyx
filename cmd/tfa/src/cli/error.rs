use crate::{app, tui};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    App { source: app::Error },

    #[snafu(transparent)]
    Tui { source: tui::Error },

    #[snafu(display("can't write to stdout"))]
    Print { source: io::Error },

    #[snafu(display("can't read the answer"))]
    Answer { source: io::Error },

    #[snafu(display(
        "the vault isn't initialized, run secrets init"
    ))]
    NeedInit,

    #[snafu(display("the vault wasn't initialized"))]
    Declined,

    #[snafu(display("can't start secrets init"))]
    Secrets { source: io::Error },

    #[snafu(display("secrets init failed"))]
    InitFailed,
}
