use fs_more::error::{
    CopyDirectoryError, FileError, MoveDirectoryError,
};
use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't operate on the filesystem root"))]
    Root,

    #[snafu(display("{} has no name", path.display()))]
    Unnamed { path: PathBuf },

    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("select at least one entry"))]
    Empty,

    #[snafu(display("choose a destination directory"))]
    Destination,

    #[snafu(display("source and destination overlap: {}", path.display()))]
    Overlap { path: PathBuf },

    #[snafu(display(
        "selected sources have the same destination: {}",
        path.display()
    ))]
    Collision { path: PathBuf },

    #[snafu(display(
        "resolve destination collisions before applying"
    ))]
    Unresolved,

    #[snafu(display("{} has no destination", path.display()))]
    Unplanned { path: PathBuf },

    #[snafu(display("{} appeared or wasn't approved", path.display()))]
    Unapproved { path: PathBuf },

    #[snafu(display("won't overwrite the symbolic link {}", path.display()))]
    Symlink { path: PathBuf },

    #[snafu(display(
        "{} and its destination have different types",
        path.display()
    ))]
    Mismatch { path: PathBuf },

    #[snafu(display(
        "{} and its destination are the same filesystem entry",
        path.display()
    ))]
    Same { path: PathBuf },

    #[snafu(display(
        "choose an unused destination for the symbolic link {}",
        path.display()
    ))]
    Occupied { path: PathBuf },

    #[snafu(display("can't link {}", path.display()))]
    Link { path: PathBuf, source: io::Error },

    #[snafu(display("can't remove {}", path.display()))]
    Remove { path: PathBuf, source: io::Error },

    #[snafu(display(
        "{} isn't a file, directory or symbolic link",
        path.display()
    ))]
    Special { path: PathBuf },

    #[snafu(display("can't copy the directory"))]
    CopyDirectory { source: CopyDirectoryError },

    #[snafu(display("can't move the directory"))]
    MoveDirectory { source: MoveDirectoryError },

    #[snafu(display("can't transfer the file"))]
    File { source: FileError },

    #[snafu(display(
        "{} {} ({completed} entries completed)",
        label,
        path.display()
    ))]
    Entry {
        label: &'static str,
        path: PathBuf,
        completed: usize,
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },
}
