use crate::{model, worker};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Session { source: ::tui::Error },

    #[snafu(transparent)]
    Worker { source: worker::Error },

    #[snafu(transparent)]
    Model { source: model::Error },

    #[snafu(display("can't read terminal input"))]
    Poll { source: io::Error },
}
