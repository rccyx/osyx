use crate::{privilege, reader};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Session { source: ::tui::Error },

    #[snafu(display("can't read terminal input"))]
    Poll { source: io::Error },

    #[snafu(display("can't start the async runtime"))]
    Runtime { source: io::Error },

    #[snafu(display("the fingerprint worker stopped"))]
    Worker,

    #[snafu(transparent)]
    Reader { source: reader::Error },

    #[snafu(transparent)]
    Privilege { source: privilege::Error },
}
