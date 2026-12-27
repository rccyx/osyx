use crate::{browser, hardware, image, screen, storage};
use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Storage { source: storage::Error },

    #[snafu(transparent)]
    Hardware { source: hardware::Error },

    #[snafu(transparent)]
    Image { source: image::Error },

    #[snafu(transparent)]
    Screen { source: screen::Error },

    #[snafu(transparent)]
    Browser { source: browser::Error },

    #[snafu(display("can't start the async runtime"))]
    Runtime { source: io::Error },

    #[snafu(display("no USB device {target}"))]
    NoDevice { target: String },

    #[snafu(display("can't write to stdout"))]
    Print { source: io::Error },

    #[snafu(display("{} isn't a device path", path.display()))]
    NotDevice { path: PathBuf },

    #[snafu(display("can't read the confirmation"))]
    Stdin { source: io::Error },

    #[snafu(display("operation canceled"))]
    Canceled,
}
