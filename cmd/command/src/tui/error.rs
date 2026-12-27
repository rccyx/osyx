use crate::transfer;
use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Session { source: ::tui::Error },

    #[snafu(transparent)]
    Transfer { source: transfer::Error },

    #[snafu(display("can't read terminal input"))]
    Poll { source: io::Error },

    #[snafu(display("removal has no destination"))]
    Removal,

    #[snafu(display("HOME isn't set, pass a destination directory"))]
    Home,

    #[snafu(display("can't open {}", path.display()))]
    Open { path: PathBuf, source: io::Error },

    #[snafu(display("{} isn't a directory", path.display()))]
    Directory { path: PathBuf },

    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("can't search"))]
    Search { source: ignore::Error },

    #[snafu(display("{hint}"))]
    Unselected { hint: &'static str },

    #[snafu(display("the destination pane is missing"))]
    Pane,

    #[snafu(display(
        "resolve collisions with s: skip or r: merge/overwrite"
    ))]
    Unresolved,

    #[snafu(display("this entry has no destination collision"))]
    NoCollision,

    #[snafu(display("the operation worker crashed"))]
    Worker,
}
