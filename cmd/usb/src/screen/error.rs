use crate::{image, storage};
use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Session { source: tui::Error },

    #[snafu(transparent)]
    Storage { source: storage::Error },

    #[snafu(transparent)]
    Image { source: image::Error },

    #[snafu(display("can't read terminal input"))]
    Poll { source: io::Error },

    #[snafu(display("can't start the USB worker runtime"))]
    Runtime { source: io::Error },

    #[snafu(display("USB worker terminated unexpectedly"))]
    Worker,

    #[snafu(display("no USB worker is running"))]
    NoWorker,

    #[snafu(display("drive holding {} disconnected", device.display()))]
    DriveGone { device: PathBuf },

    #[snafu(display("select a filesystem volume or physical drive"))]
    NoTarget,
}
