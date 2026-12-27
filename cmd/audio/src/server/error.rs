use crate::backend;
use pulse::error::PAErr;
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Backend { source: backend::Error },

    #[snafu(display("can't subscribe to audio changes"))]
    Subscribe,

    #[snafu(display("can't restart audio services"))]
    Restart { source: io::Error },

    #[snafu(display("restart failed: {stderr}"))]
    RestartFailed { stderr: String },

    #[snafu(display("audio command failed"))]
    Command { source: PAErr },

    #[snafu(display("can't read audio objects"))]
    List { source: PAErr },

    #[snafu(display("audio object no longer exists"))]
    Gone,

    #[snafu(display("device no longer exists"))]
    DeviceGone,

    #[snafu(display("stream no longer exists"))]
    StreamGone,

    #[snafu(display("destination device no longer exists"))]
    DestinationGone,

    #[snafu(display("select an application stream to move"))]
    NotStream,

    #[snafu(display("select a device to change its port"))]
    NotDevice,

    #[snafu(display("invalid port name"))]
    PortName,

    #[snafu(display("volume must be between 0 and 150 percent"))]
    VolumeRange,

    #[snafu(display("this stream doesn't expose volume control"))]
    NotWritable,

    #[snafu(display(
        "default changed, but some streams couldn't move: {failures}"
    ))]
    MoveFailed { failures: String },

    #[snafu(display("microphone test stream disconnected"))]
    TestDisconnected,

    #[snafu(display("can't create the microphone test stream"))]
    CreateTest,

    #[snafu(display("can't start the microphone test"))]
    StartTest { source: PAErr },

    #[snafu(display("stop recording before replaying"))]
    StillRecording,

    #[snafu(display("record a microphone test first"))]
    NothingRecorded,

    #[snafu(display("can't create the test playback stream"))]
    CreatePlayback,

    #[snafu(display("can't play the microphone test"))]
    Play { source: PAErr },

    #[snafu(display("can't read the microphone test"))]
    ReadTest { source: PAErr },

    #[snafu(display("can't release the microphone buffer"))]
    ReleaseTest { source: PAErr },

    #[snafu(display("microphone test playback failed"))]
    PlaybackFailed,

    #[snafu(display("can't read the playback buffer size"))]
    BufferSize,

    #[snafu(display("invalid playback position"))]
    Position,

    #[snafu(display("can't write the microphone test playback"))]
    WritePlayback { source: PAErr },
}
