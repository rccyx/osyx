use crate::{model, operation, screen, worker};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Screen { source: screen::Error },

    #[snafu(transparent)]
    Worker { source: worker::Error },

    #[snafu(transparent)]
    Model { source: model::Error },

    #[snafu(transparent)]
    Operation { source: operation::Error },

    #[snafu(display("unexpected initial Bluetooth response"))]
    Startup,

    #[snafu(display("not a Bluetooth control command"))]
    Unsupported,

    #[snafu(display("forget canceled"))]
    Canceled,

    #[snafu(display("interactive confirmation requires a terminal"))]
    Terminal,

    #[snafu(display("can't write the output"))]
    Write { source: io::Error },

    #[snafu(display("can't read the answer"))]
    Read { source: io::Error },
}
