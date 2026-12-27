use crate::{model, prompt, wireless};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    // boxed so a terminal failure doesn't double the size of every result
    #[snafu(transparent)]
    Terminal {
        #[snafu(source(from(tui::Error, Box::new)))]
        source: Box<tui::Error>,
    },

    #[snafu(transparent)]
    Wireless { source: wireless::Error },

    #[snafu(transparent)]
    Prompt { source: prompt::Error },

    #[snafu(transparent)]
    Model { source: model::Error },

    #[snafu(display("can't read the terminal size"))]
    Size { source: io::Error },

    #[snafu(display("can't read terminal input"))]
    Input { source: io::Error },

    #[snafu(display("wait for fresh Wi-Fi readings"))]
    Stale,

    #[snafu(display(
        "Wi-Fi snapshot is stale, refresh before confirming"
    ))]
    StaleConfirm,

    #[snafu(display("select a wireless interface"))]
    NoInterface,

    #[snafu(display("no network selected, scan first"))]
    NoNetwork,

    #[snafu(display("no saved network selected"))]
    NoSaved,

    #[snafu(display("saved network not found"))]
    NoProfile,

    #[snafu(display("network is already connected"))]
    AlreadyConnected,

    #[snafu(display("connect to the selected network first"))]
    NotConnected,

    #[snafu(display("selected network isn't connected"))]
    SelectedDisconnected,

    #[snafu(display(
        "selected profile isn't connected on this interface"
    ))]
    ProfileDisconnected,

    #[snafu(display("reviewed wireless interface disappeared"))]
    InterfaceGone,
}
