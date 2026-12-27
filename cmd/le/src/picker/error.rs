use crate::envfile;
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Session { source: tui::Error },

    #[snafu(transparent)]
    Envfile { source: envfile::Error },

    #[snafu(display("can't read terminal input"))]
    Poll { source: io::Error },

    #[snafu(display("can't read the current directory"))]
    CurrentDir { source: io::Error },

    #[snafu(display("file worker ended"))]
    WorkerEnded,
}
