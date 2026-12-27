use crate::{browser, import};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Browser { source: browser::Error },

    #[snafu(transparent)]
    Import { source: import::Error },

    #[snafu(display("can't write to stdout"))]
    Print { source: io::Error },
}
