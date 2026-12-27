use crate::{catalog, import, settings, system};
use snafu::Snafu;
use std::{io, num::ParseIntError, path::PathBuf, str::Utf8Error};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Session { source: tui::Error },

    #[snafu(transparent)]
    System { source: system::Error },

    #[snafu(transparent)]
    Catalog { source: catalog::Error },

    #[snafu(transparent)]
    Import { source: import::Error },

    #[snafu(transparent)]
    Settings { source: settings::Error },

    #[snafu(display("can't read terminal input"))]
    Poll { source: io::Error },

    #[snafu(display("font worker stopped"))]
    WorkerEnded,

    #[snafu(display("can't list {}", path.display()))]
    ReadDir { path: PathBuf, source: io::Error },

    #[snafu(display("can't prepare the preview fonts"))]
    Prepare { source: io::Error },

    #[snafu(display("fc-list printed non-UTF-8 output"))]
    Encoding { source: Utf8Error },

    #[snafu(display("can't load the rendered specimen"))]
    Image { source: image::ImageError },

    #[snafu(display("missing Fontconfig glyph coverage"))]
    MissingCoverage,

    #[snafu(display("can't isolate face {index} in {}", path.display()))]
    Isolate { index: u32, path: PathBuf },

    #[snafu(display("can't parse glyph range {token}"))]
    Charset {
        token: String,
        source: ParseIntError,
    },

    #[snafu(display("selected face has no glyph coverage"))]
    NoCoverage,

    #[snafu(display("selected face has no printable glyphs"))]
    NoGlyphs,
}
