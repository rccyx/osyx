use crate::{model, tui, wireless};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Wireless { source: wireless::Error },

    // boxed so the screen's errors don't double the size of every result
    #[snafu(transparent)]
    Tui {
        #[snafu(source(from(tui::Error, Box::new)))]
        source: Box<tui::Error>,
    },

    #[snafu(transparent)]
    Model { source: model::Error },

    #[snafu(display("can't write to the terminal"))]
    Write { source: io::Error },

    #[snafu(display("Wi-Fi snapshot unavailable"))]
    NoSnapshot,

    #[snafu(display("no wireless interface found"))]
    NoInterface,

    #[snafu(display("hidden join detects security automatically"))]
    HiddenSecurity,

    #[snafu(display("not connected to Wi-Fi"))]
    Disconnected,

    #[snafu(display("network not found in scan results"))]
    NotFound,

    #[snafu(display(
        "scan completed but refreshed networks are unavailable"
    ))]
    Refresh { source: wireless::Error },

    #[snafu(display(
        "QR sharing requires a terminal (contains credentials)"
    ))]
    NotTerminal,

    #[snafu(display("can't read the terminal size"))]
    Size { source: io::Error },

    #[snafu(display("enlarge the terminal to fit the full QR code"))]
    Cramped,

    #[snafu(display(
        "confirmation requires a terminal or explicit --yes"
    ))]
    Tty { source: io::Error },
}
