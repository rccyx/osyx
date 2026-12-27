use crate::system;
use snafu::Snafu;
use std::{
    io, num::TryFromIntError, path::PathBuf, string::FromUtf8Error,
};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    System { source: system::Error },

    #[snafu(display("a font tool printed non-UTF-8 output"))]
    Encoding { source: FromUtf8Error },

    #[snafu(display("GTK font changed after review"))]
    GtkChanged,

    #[snafu(display("GTK read-back returned {actual}"))]
    GtkReadBack { actual: String },

    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("Fontconfig returned no face"))]
    NoFace,

    #[snafu(display("Fontconfig file offset doesn't fit in memory"))]
    Offset { source: TryFromIntError },

    #[snafu(display("can't parse the Fontconfig configuration"))]
    Xml { source: quick_xml::Error },

    #[snafu(display("expected one fontconfig root"))]
    Root,

    #[snafu(display("duplicate Fontconfig start marker"))]
    DuplicateMarker,

    #[snafu(display("missing Fontconfig start marker"))]
    MissingMarker,

    #[snafu(display("incomplete Fontconfig configuration"))]
    Incomplete,

    #[snafu(display("missing closing fontconfig tag"))]
    NoClosing,

    #[snafu(display("{} must be a regular file", path.display()))]
    NotFile { path: PathBuf },

    #[snafu(display("can't check {}", path.display()))]
    Inspect { path: PathBuf, source: io::Error },

    #[snafu(display("{} has no parent directory", path.display()))]
    NoParent { path: PathBuf },

    #[snafu(display("can't create {}", path.display()))]
    CreateDir { path: PathBuf, source: io::Error },

    #[snafu(display("can't lock {}", path.display()))]
    Lock { path: PathBuf, source: io::Error },

    #[snafu(display("can't write {}", path.display()))]
    Write { path: PathBuf, source: io::Error },

    #[snafu(display("can't replace {}", path.display()))]
    Persist {
        path: PathBuf,
        source: tempfile::PersistError,
    },

    #[snafu(display("can't remove {}", path.display()))]
    Remove { path: PathBuf, source: io::Error },

    #[snafu(display("{} changed after review", path.display()))]
    Changed { path: PathBuf },

    #[snafu(display("{} changed during verification", path.display()))]
    ChangedDuringVerify { path: PathBuf },

    #[snafu(display("{target} at {size} pt resolves to {actual}"))]
    Resolves {
        target: &'static str,
        size: u16,
        actual: String,
    },

    #[snafu(display("Fontconfig configuration restored"))]
    Restored {
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },

    #[snafu(display("can't restore {} after: {verify}", path.display()))]
    RestoreFailed {
        path: PathBuf,
        verify: String,
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },
}
