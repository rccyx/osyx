use snafu::Snafu;
use std::num::TryFromIntError;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("recording has no pixels"))]
    Empty,

    #[snafu(display("recording dimensions overflow"))]
    Dimensions,

    #[snafu(display("scaled recording width is out of range"))]
    Width { source: TryFromIntError },

    #[snafu(display("region crosses monitor boundaries"))]
    CrossesMonitors,

    #[snafu(display("region offset is out of range"))]
    Offset { source: TryFromIntError },

    #[snafu(display("region is smaller than one pixel"))]
    Tiny,

    #[snafu(display("output geometry is empty"))]
    EmptyOutput,

    #[snafu(display("output geometry overflows"))]
    Overflow,

    #[snafu(display("scaled region is out of range"))]
    Range { source: TryFromIntError },
}
