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
}
