use crate::{config, files, gpg};
use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Tui { source: tui::Error },

    #[snafu(transparent)]
    Gpg { source: gpg::Error },

    #[snafu(transparent)]
    Files { source: files::Error },

    #[snafu(transparent)]
    Config { source: config::Error },

    #[snafu(display("can't read terminal input"))]
    Poll { source: io::Error },

    #[snafu(display("can't read the working directory"))]
    Directory { source: io::Error },

    #[snafu(display("can't open {}", path.display()))]
    Open { path: PathBuf, source: io::Error },

    #[snafu(display("can't list {}", path.display()))]
    List {
        path: PathBuf,
        source: file_tree::Error,
    },

    #[snafu(display("can't search the directory"))]
    Search { source: file_tree::Error },

    #[snafu(display("search found {} outside the directory", path.display()))]
    Outside { path: PathBuf },

    #[snafu(display("select a file"))]
    Unselected,

    #[snafu(display("select a file or directory"))]
    Unpicked,

    #[snafu(display("no matching recipient key"))]
    Recipient,

    #[snafu(display("no matching selection"))]
    Selection,

    #[snafu(display("no default key configured"))]
    Unconfigured,

    #[snafu(display("operation worker ended"))]
    Worker,
}
