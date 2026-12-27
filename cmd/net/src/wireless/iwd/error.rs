use crate::{model, qr, wireless::bus, wireless::flow};
use snafu::Snafu;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Bus { source: bus::Error },

    #[snafu(transparent)]
    Flow { source: flow::Error },

    #[snafu(transparent)]
    Model { source: model::Error },

    #[snafu(transparent)]
    Qr { source: qr::Error },

    #[snafu(display("iwd {method} failed"))]
    Call {
        method: &'static str,
        source: zbus::Error,
    },

    #[snafu(display("can't set {name}"))]
    Set {
        name: &'static str,
        source: zbus::fdo::Error,
    },

    #[snafu(display("can't open {interface} on iwd"))]
    Open {
        interface: &'static str,
        source: zbus::Error,
    },

    #[snafu(display("invalid D-Bus path {path}"))]
    Path {
        path: &'static str,
        source: zbus::Error,
    },

    #[snafu(display("can't serve the authentication agent"))]
    Serve { source: zbus::Error },

    #[snafu(display("can't close the authentication connection"))]
    Close { source: zbus::Error },

    #[snafu(display(
        "wireless interface changed, refresh and retry"
    ))]
    InterfaceChanged,

    #[snafu(display("saved network changed, refresh first"))]
    ProfileChanged,

    #[snafu(display("network identity changed, scan again"))]
    NetworkChanged,

    #[snafu(display("network belongs to a different interface"))]
    ForeignNetwork,

    #[snafu(display("selected device isn't an enabled station"))]
    NotStation,

    #[snafu(display("station is already {state}"))]
    Transition { state: String },

    #[snafu(display(
        "device power didn't reach the requested state"
    ))]
    PowerMismatch,

    #[snafu(display(
        "saved network is outside the current scan, scan first"
    ))]
    OutsideScan,

    #[snafu(display("network is already connected"))]
    AlreadyConnected,

    #[snafu(display(
        "can't find the iwd state directory, pass net qr --state-dir"
    ))]
    StateDirectory { source: bus::Error },

    #[snafu(display(
        "connection attempt failed ({})",
        _aftermath(cancellation.as_deref(), cleanup.as_deref())
    ))]
    Attempt {
        source: Box<Self>,
        cancellation: Option<Box<Self>>,
        cleanup: Option<Box<Self>>,
    },

    #[snafu(display(
        "connected, but the authentication agent cleanup failed"
    ))]
    Cleanup { source: Box<Self> },

    #[snafu(display(
        concat!(
            "can't release the authentication agent ",
            "(closing its connection also failed: {})",
        ),
        ::tui::error_chain(&**close)
    ))]
    Release { source: Box<Self>, close: Box<Self> },
}

impl Error {
    pub const fn canceled(&self) -> bool {
        matches!(self, Self::Flow { source } if source.canceled())
    }
}

fn _aftermath(
    cancellation: Option<&Error>,
    cleanup: Option<&Error>,
) -> String {
    let cancellation = cancellation.map(|error| {
        format!(
            "couldn't verify the cancellation, check the link state: {}",
            ::tui::error_chain(error)
        )
    });
    let cleanup = cleanup.map(|error| {
        format!(
            "the authentication agent cleanup failed: {}",
            ::tui::error_chain(error)
        )
    });
    [cancellation, cleanup]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", and ")
}
