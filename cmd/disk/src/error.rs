use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Tui { source: crate::tui::Error },

    #[snafu(display("can't find the current directory"))]
    Directory { source: io::Error },
}
