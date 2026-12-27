use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Session { source: ::tui::Error },

    #[snafu(display("can't read terminal input"))]
    Poll { source: io::Error },

    #[snafu(display("audio worker stopped"))]
    WorkerStopped,
}
