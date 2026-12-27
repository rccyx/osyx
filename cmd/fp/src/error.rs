use crate::{browser, privilege, reader};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Browser { source: browser::Error },

    #[snafu(transparent)]
    Reader { source: reader::Error },

    #[snafu(transparent)]
    Privilege { source: privilege::Error },

    #[snafu(display("can't start the async runtime"))]
    Runtime { source: io::Error },

    #[snafu(display("can't write the status report"))]
    Print { source: io::Error },
}
