use crate::{awww, library, thumbnail};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Session { source: tui::Error },

    #[snafu(transparent)]
    Library { source: library::Error },

    #[snafu(transparent)]
    Awww { source: awww::Error },

    #[snafu(transparent)]
    Thumbnail { source: thumbnail::Error },

    #[snafu(display("can't read the terminal size"))]
    Size { source: io::Error },

    #[snafu(display("can't read terminal input"))]
    Poll { source: io::Error },

    #[snafu(display("wallpaper worker stopped"))]
    Worker,
}
