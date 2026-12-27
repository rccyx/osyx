use crate::geometry;
use ffmpeg_next as ff;
use snafu::Snafu;
use std::{io, num::TryFromIntError, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't initialize FFmpeg"))]
    Init { source: ff::Error },

    #[snafu(display("{} has no parent directory", path.display()))]
    Parent { path: PathBuf },

    #[snafu(display(
        "can't create a temporary recording in {}",
        path.display()
    ))]
    Temporary { path: PathBuf, source: io::Error },

    #[snafu(display("can't open {} for writing", path.display()))]
    Output { path: PathBuf, source: ff::Error },

    #[snafu(display("{codec} encoder unavailable"))]
    Codec { codec: &'static str },

    #[snafu(display("can't open the {codec} encoder"))]
    Encoder {
        codec: &'static str,
        source: ff::Error,
    },

    #[snafu(display("can't add the {codec} stream"))]
    Stream {
        codec: &'static str,
        source: ff::Error,
    },

    #[snafu(display("can't write the MP4 header"))]
    Header { source: ff::Error },

    #[snafu(display("can't write the MP4 trailer"))]
    Trailer { source: ff::Error },

    #[snafu(display("can't sync {}", path.display()))]
    Sync { path: PathBuf, source: io::Error },

    #[snafu(display("can't save the recording to {}", path.display()))]
    Persist { path: PathBuf, source: io::Error },

    #[snafu(display("output stream {index} is missing"))]
    MissingStream { index: usize },

    #[snafu(display("can't send a frame to the encoder"))]
    Send { source: ff::Error },

    #[snafu(display("can't receive an encoded packet"))]
    Receive { source: ff::Error },

    #[snafu(display("can't write an encoded packet"))]
    Write { source: ff::Error },

    #[snafu(display("audio encoding wasn't enabled"))]
    AudioDisabled,

    #[snafu(display("audio sample rate is out of range"))]
    Rate { source: TryFromIntError },

    #[snafu(display(
        "AAC frame holds {size} samples, expected 1024"
    ))]
    AacFrame { size: u32 },

    #[snafu(display(
        "audio block holds {len} samples, expected 2048"
    ))]
    Block { len: usize },

    #[snafu(display("can't round the video size to even"))]
    Even,

    #[snafu(display("video dimensions changed mid recording"))]
    Resized,

    #[snafu(display("can't create the video scaler"))]
    Scaler { source: ff::Error },

    #[snafu(display("can't scale a video frame"))]
    Scale { source: ff::Error },

    #[snafu(display("encoder stride is narrower than a video row"))]
    Stride,

    #[snafu(display(
        "recording region is outside the captured frame"
    ))]
    Outside,

    #[snafu(display("pixel buffer size overflows"))]
    Overflow,

    #[snafu(display("pixel coordinate is out of range"))]
    Range { source: TryFromIntError },

    #[snafu(display("captured frame is truncated"))]
    Truncated,

    #[snafu(transparent)]
    Geometry { source: geometry::Error },
}
