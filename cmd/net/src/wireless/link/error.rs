use snafu::Snafu;
use std::{
    io,
    num::{ParseFloatError, ParseIntError},
    process::ExitStatus,
    str::Utf8Error,
};
use tokio::{task::JoinError, time::error::Elapsed};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't run {program}"))]
    Spawn {
        program: &'static str,
        source: io::Error,
    },

    #[snafu(display("{program} timed out"))]
    Timeout {
        program: &'static str,
        source: Elapsed,
    },

    #[snafu(display("{program} exited {status}: {stderr}"))]
    Exit {
        program: &'static str,
        status: ExitStatus,
        stderr: String,
    },

    #[snafu(display("can't decode {what}"))]
    Decode {
        what: &'static str,
        source: serde_json::Error,
    },

    #[snafu(display("{what} isn't UTF-8"))]
    Text {
        what: &'static str,
        source: Utf8Error,
    },

    #[snafu(display("can't list interface addresses"))]
    Addresses { source: nix::Error },

    #[snafu(display("{what} missing"))]
    Missing { what: &'static str },

    #[snafu(display("invalid {what}"))]
    Count {
        what: &'static str,
        source: ParseIntError,
    },

    #[snafu(display("invalid ping round trip time"))]
    Rtt { source: ParseFloatError },

    #[snafu(display("ping reported {received} of {sent} packets"))]
    Counts { sent: u16, received: u16 },

    #[snafu(display("malformed {what}: {line}"))]
    Malformed { what: &'static str, line: String },

    #[snafu(display("hostname lookup task failed"))]
    Lookup { source: JoinError },
}
