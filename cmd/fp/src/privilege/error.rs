use crate::reader;
use snafu::Snafu;
use std::{io, process::ExitStatus};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't run sudo"))]
    Sudo { source: io::Error },

    #[snafu(display("sudo authentication failed ({status})"))]
    Authenticate { status: ExitStatus },

    #[snafu(display("can't locate the fp executable"))]
    Executable { source: io::Error },

    #[snafu(display("can't start the privileged fp process"))]
    Spawn { source: io::Error },

    #[snafu(display("privileged fp process has no {stream} pipe"))]
    Pipe { stream: &'static str },

    #[snafu(display("can't read from the privileged fp process"))]
    Read { source: io::Error },

    #[snafu(display("can't wait for the privileged fp process"))]
    Wait { source: io::Error },

    #[snafu(display("{stderr}"))]
    Failed { status: ExitStatus, stderr: String },

    #[snafu(display("privileged fp process sent {line:?}"))]
    Wire { line: String },

    #[snafu(display(
        "privileged fp process exited without an outcome"
    ))]
    Silent,

    #[snafu(display("fp __root only runs through sudo"))]
    SudoUser,

    #[snafu(display("invalid reader path {path:?}"))]
    Path { path: String, source: zbus::Error },

    #[snafu(display("invalid finger {name:?}"))]
    Finger { name: String },

    #[snafu(display("invalid scan type {token:?}"))]
    Scan { token: String },

    #[snafu(display("can't start the async runtime"))]
    Runtime { source: io::Error },

    #[snafu(transparent)]
    Reader { source: reader::Error },

    #[snafu(display("can't send progress to fp"))]
    Send { source: io::Error },

    #[snafu(display("progress writer panicked"))]
    Panicked,
}
