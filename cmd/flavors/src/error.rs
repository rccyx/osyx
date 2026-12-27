use crate::{gallery, library, switch};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Gallery { source: gallery::Error },

    #[snafu(transparent)]
    Library { source: library::Error },

    #[snafu(transparent)]
    Switch { source: switch::Error },

    #[snafu(display("HOME is required to locate OSyx flavors"))]
    Home,

    #[snafu(display("can't write to the terminal"))]
    Print { source: io::Error },
}
