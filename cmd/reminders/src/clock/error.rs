use snafu::Snafu;
use std::num::TryFromIntError;
use time::error::{ComponentRange, Format};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("the current time is out of range"))]
    Now { source: TryFromIntError },

    #[snafu(display("the timestamp {timestamp} is out of range"))]
    Timestamp {
        timestamp: i64,
        source: ComponentRange,
    },

    #[snafu(display("can't format the timestamp {timestamp}"))]
    Format { timestamp: i64, source: Format },
}
