use snafu::Snafu;
use std::io;
use wl_clipboard_rs::copy;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't find the running executable"))]
    Executable { source: io::Error },

    #[snafu(display("can't start the Wayland clipboard owner"))]
    Spawn { source: io::Error },

    #[snafu(display("the clipboard owner has no {stream}"))]
    Stream { stream: &'static str },

    #[snafu(display("can't send text to the clipboard owner"))]
    Send { source: io::Error },

    #[snafu(display("can't read the clipboard owner's reply"))]
    Reply { source: io::Error },

    #[snafu(display("the Wayland clipboard owner failed"))]
    Owner,

    #[snafu(display("can't open the Wayland clipboard"))]
    Open { source: copy::Error },

    #[snafu(display("can't signal that the clipboard is ready"))]
    Ready { source: io::Error },

    #[snafu(display("can't serve the Wayland clipboard"))]
    Serve { source: copy::Error },
}
