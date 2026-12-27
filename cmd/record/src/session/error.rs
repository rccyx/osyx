use crate::{config, media, report, source};
use nix::errno::Errno;
use snafu::Snafu;
use std::{
    env::VarError, io, num::TryFromIntError, path::PathBuf,
    sync::mpsc::SendError, time::Instant,
};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("XDG_RUNTIME_DIR is unset"))]
    RuntimeDir,

    #[snafu(display("can't create {}", path.display()))]
    Directory { path: PathBuf, source: io::Error },

    #[snafu(display("can't open {}", path.display()))]
    LockFile { path: PathBuf, source: io::Error },

    #[snafu(display("can't lock {}", path.display()))]
    Lock { path: PathBuf, source: Errno },

    #[snafu(display("another recording is already active"))]
    Busy,

    #[snafu(display("can't open the worker log {}", path.display()))]
    Log { path: PathBuf, source: io::Error },

    #[snafu(display("can't find the record executable"))]
    Executable { source: io::Error },

    #[snafu(display("can't start the recording worker"))]
    Spawn { source: io::Error },

    #[snafu(display("worker startup pipe missing"))]
    Pipe,

    #[snafu(display("can't read the worker's startup reply"))]
    Startup { source: io::Error },

    #[snafu(display("can't wait for the recording worker"))]
    Wait { source: io::Error },

    #[snafu(display("recording failed to start, see {}", log.display()))]
    StartFailed { log: PathBuf },

    #[snafu(display(
        "can't connect to the active recorder at {}",
        path.display()
    ))]
    Connect { path: PathBuf, source: io::Error },

    #[snafu(display("can't read the recorder's reply"))]
    Reply { source: io::Error },

    #[snafu(display("recording failed: {reply}"))]
    Failed { reply: String },

    #[snafu(display("can't listen on {}", path.display()))]
    Listen { path: PathBuf, source: io::Error },

    #[snafu(display("can't remove {}", path.display()))]
    Remove { path: PathBuf, source: io::Error },

    #[snafu(display("can't register signal handlers"))]
    Signal { source: io::Error },

    #[snafu(display("stop listener failed"))]
    Accept { source: io::Error },

    #[snafu(display("{thread} thread panicked"))]
    Panicked { thread: &'static str },

    #[snafu(display("can't reply to the starting process"))]
    Stdout { source: io::Error },

    #[snafu(display("recording clock overflowed"))]
    Clock { source: TryFromIntError },

    #[snafu(display(
        "recording interrupted ({}), then MP4 finalization failed",
        report::chain(interrupted.as_ref())
    ))]
    Finalize {
        interrupted: Box<Self>,
        source: media::Error,
    },

    #[snafu(display("{title}: no available devices"))]
    NoDevices { title: String },

    #[snafu(display("{title}: an interactive terminal is required"))]
    NoTerminal { title: String },

    #[snafu(display("can't switch the terminal to raw input"))]
    RawMode { source: io::Error },

    #[snafu(display("can't restore terminal input"))]
    Restore { source: io::Error },

    #[snafu(display("can't open the audio device picker"))]
    Terminal { source: io::Error },

    #[snafu(display("can't read device picker input"))]
    Input { source: io::Error },

    #[snafu(display("can't draw the audio device picker"))]
    Draw { source: io::Error },

    #[snafu(display("can't clear the device picker"))]
    Clear { source: io::Error },

    #[snafu(display("can't restore the terminal cursor"))]
    Cursor { source: io::Error },

    #[snafu(display(
        "selected audio device wasn't passed to the worker in {key}"
    ))]
    Device { key: &'static str, source: VarError },

    #[snafu(display("audio capture failed to start"))]
    AudioStart,

    #[snafu(display("recorder startup pipe closed"))]
    AudioReady { source: SendError<Instant> },

    #[snafu(display("audio capture stopped unexpectedly"))]
    AudioStopped,

    #[snafu(display("audio encoder can't keep up with capture"))]
    AudioBehind,

    #[snafu(display("audio encoder closed"))]
    AudioClosed,

    #[snafu(transparent)]
    Audio { source: audio::capture::Error },

    #[snafu(transparent)]
    Config { source: config::Error },

    #[snafu(transparent)]
    Media { source: media::Error },

    #[snafu(transparent)]
    Source { source: source::Error },
}
