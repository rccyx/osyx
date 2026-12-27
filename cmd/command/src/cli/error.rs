use crate::{bundle, clipboard, tui};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Bundle { source: bundle::Error },

    #[snafu(transparent)]
    Clipboard { source: clipboard::Error },

    #[snafu(transparent)]
    Browser { source: tui::Error },

    #[snafu(display("can't write the bundle"))]
    Print { source: io::Error },
}
