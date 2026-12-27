use snafu::Snafu;
use std::{io, process::ExitStatus};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't start {program}"))]
    Start { program: String, source: io::Error },

    #[snafu(display("{program} exited with {status}: {stderr}"))]
    Failed {
        program: String,
        status: ExitStatus,
        stderr: String,
    },

    #[snafu(display("HOME isn't an absolute path"))]
    Home,
}
