use crate::{clock, delivery, queue};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Session { source: ::tui::Error },

    #[snafu(transparent)]
    Delivery { source: delivery::Error },

    #[snafu(transparent)]
    Queue { source: queue::Error },

    #[snafu(transparent)]
    Clock { source: clock::Error },

    #[snafu(display("can't read terminal input"))]
    Poll { source: io::Error },
}
