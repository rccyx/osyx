use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't start the notification runtime"))]
    Runtime { source: io::Error },

    #[snafu(display("can't reach the session bus"))]
    Bus { source: zbus::Error },

    #[snafu(display("can't send the desktop notification"))]
    Notify { source: zbus::Error },

    #[snafu(display(
        "can't copy the recording path to the clipboard"
    ))]
    Clipboard {
        source: wl_clipboard_rs::copy::Error,
    },
}
