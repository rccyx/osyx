use crate::{bus, journal, screen};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Bus { source: bus::Error },

    #[snafu(transparent)]
    Journal { source: journal::Error },

    #[snafu(transparent)]
    Screen { source: screen::Error },

    #[snafu(display("can't start the async runtime"))]
    Runtime { source: io::Error },

    #[snafu(display("can't write the output"))]
    Print { source: io::Error },

    #[snafu(display("{name:?} isn't one exact unit name"))]
    Name { name: String },

    #[snafu(display("no installed or loaded unit {name}"))]
    Missing { name: String },
}
