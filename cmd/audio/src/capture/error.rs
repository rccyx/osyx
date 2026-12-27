use crate::backend;
use pulse::error::PAErr;
use snafu::Snafu;
use std::num::TryFromIntError;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Backend { source: backend::Error },

    #[snafu(display("no audio input requested"))]
    NoInput,

    #[snafu(display("audio capture startup timed out"))]
    StartupTimeout,

    #[snafu(display(
        "audio server didn't connect to selected source {name}"
    ))]
    WrongSource { name: String },

    #[snafu(display("audio capture stream disconnected"))]
    Disconnected,

    #[snafu(display("can't create the audio capture stream"))]
    CreateStream,

    #[snafu(display(
        "can't connect to selected audio source {name}"
    ))]
    ConnectSource { name: String, source: PAErr },

    #[snafu(display("can't read capture samples"))]
    Read { source: PAErr },

    #[snafu(display("can't release capture samples"))]
    Release { source: PAErr },

    #[snafu(display("selected output {sink} has no monitor source"))]
    NoMonitor { sink: String },

    #[snafu(display("selected microphone {name} is unavailable"))]
    Microphone { name: String },

    #[snafu(display("can't enumerate audio devices"))]
    Enumerate,

    #[snafu(display("no audio sources selected"))]
    NoSources,

    #[snafu(display("too many audio sources"))]
    SourceCount { source: TryFromIntError },

    #[snafu(display("mixed sample is out of range"))]
    SampleRange { source: TryFromIntError },

    #[snafu(display("unaligned stereo audio"))]
    Unaligned,

    #[snafu(display("unaligned stereo audio gap"))]
    UnalignedGap,

    #[snafu(display("invalid audio buffer"))]
    Buffer,
}
