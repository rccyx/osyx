use super::files;
use crate::storage;
use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Files { source: files::Error },

    #[snafu(transparent)]
    Session { source: tui::Error },

    #[snafu(display("USB volume disconnected"))]
    Disconnected { source: storage::Error },

    #[snafu(display("can't read terminal input"))]
    Poll { source: io::Error },

    #[snafu(display("can't open /"))]
    Root { source: io::Error },

    #[snafu(display("can't read the current directory"))]
    CurrentDir { source: io::Error },

    #[snafu(display(
        "current directory {} isn't absolute",
        path.display()
    ))]
    Relative {
        path: PathBuf,
        source: std::path::StripPrefixError,
    },

    #[snafu(display("can't duplicate a directory handle"))]
    Duplicate { source: io::Error },

    #[snafu(display("pane {index} doesn't exist"))]
    NoPane { index: usize },

    #[snafu(display("can't inspect directory {}", path.display()))]
    InspectDirectory { path: PathBuf, source: io::Error },

    #[snafu(display("directory {} changed on disk", path.display()))]
    DirectoryChanged { path: PathBuf },

    #[snafu(display("select a file or folder"))]
    NothingSelected,

    #[snafu(display("choose a destination"))]
    ChooseDestination,

    #[snafu(display("select one entry to rename"))]
    OneEntry,

    #[snafu(display(
        "same destination filename, press s to skip one"
    ))]
    Duplicates,

    #[snafu(display("resolve collisions using s or r"))]
    Collisions,

    #[snafu(display("destination changed since review"))]
    DestinationChanged,

    #[snafu(display("selection changed since review"))]
    SelectionChanged,

    #[snafu(display("source {} changed since review", path.display()))]
    SourceChanged { path: PathBuf },

    #[snafu(display("only regular file collisions can be replaced"))]
    NotReplaceable,

    #[snafu(display("file operation terminated unexpectedly"))]
    Worker,

    #[snafu(display("no file operation is running"))]
    NoWorker,

    #[snafu(display(
        "operation completed, but the panes didn't refresh"
    ))]
    Refresh {
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },
}
