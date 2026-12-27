use crate::{agenda, clock, delivery, queue};
use snafu::Snafu;

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(transparent)]
    Queue { source: queue::Error },

    #[snafu(transparent)]
    Clock { source: clock::Error },

    #[snafu(transparent)]
    Delivery { source: delivery::Error },

    #[snafu(transparent)]
    Agenda { source: agenda::Error },
}
