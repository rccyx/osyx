use snafu::Snafu;
use std::num::ParseIntError;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("use out:ID, in:ID, play:ID, or rec:ID"))]
    TargetFormat,

    #[snafu(display("invalid audio object id"))]
    TargetId { source: ParseIntError },
}
