use crate::{server, tui};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Server { source: server::Error },

    #[snafu(transparent)]
    Tui { source: tui::Error },

    #[snafu(display("audio object not found"))]
    NotFound,

    #[snafu(display("can't write to stdout"))]
    Print { source: io::Error },
}
