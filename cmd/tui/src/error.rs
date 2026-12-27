use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum Error {
    #[snafu(display("interactive mode needs a terminal"))]
    NotTerminal,

    #[snafu(display("can't open the controlling terminal /dev/tty"))]
    Tty { source: io::Error },

    #[snafu(display("can't prepare the terminal"))]
    Prepare { source: io::Error },

    #[snafu(display("can't restore the terminal"))]
    Restore { source: io::Error },

    #[snafu(display("can't draw to the terminal"))]
    Draw { source: io::Error },

    #[snafu(display("terminal session is suspended"))]
    Suspended,

    #[snafu(display("HOME must be an absolute directory"))]
    Home,

    #[snafu(display("can't read TUI theme {}", path.display()))]
    ReadTheme { path: PathBuf, source: io::Error },

    #[snafu(display("invalid TUI theme {}", path.display()))]
    ParseTheme {
        path: PathBuf,
        source: toml::de::Error,
    },
}
