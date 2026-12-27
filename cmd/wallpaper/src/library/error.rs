use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("HOME isn't set"))]
    Home,

    #[snafu(display("can't read {}", path.display()))]
    ReadDir { path: PathBuf, source: io::Error },

    #[snafu(display("can't read an entry in {}", path.display()))]
    Entry { path: PathBuf, source: io::Error },

    #[snafu(display("can't open {}", path.display()))]
    Open { path: PathBuf, source: io::Error },

    #[snafu(display("can't decode {}", path.display()))]
    Decode {
        path: PathBuf,
        source: image::ImageError,
    },

    #[snafu(display("can't start the JPEG thumbnail decoder"))]
    Djpeg { source: io::Error },

    #[snafu(display("can't start ImageMagick for an AVIF preview"))]
    Magick { source: io::Error },

    #[snafu(display("ImageMagick can't decode {}: {stderr}", path.display()))]
    Avif { path: PathBuf, stderr: String },
}
