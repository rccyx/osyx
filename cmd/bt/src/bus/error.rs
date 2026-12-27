use crate::model;
use snafu::Snafu;
use tokio::time::error::Elapsed;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Model { source: model::Error },

    #[snafu(display("can't connect to the system D-Bus"))]
    Connect { source: zbus::Error },

    #[snafu(display("can't reach the D-Bus daemon"))]
    Daemon { source: zbus::Error },

    #[snafu(display("BlueZ is unavailable, is bluetoothd running?"))]
    Bluez { source: zbus::Error },

    #[snafu(display("can't open {interface} at {path}"))]
    Proxy {
        interface: &'static str,
        path: String,
        source: zbus::Error,
    },

    #[snafu(display("can't read BlueZ objects"))]
    Objects { source: zbus::Error },

    #[snafu(display("BlueZ snapshot timed out"))]
    Timeout { source: Elapsed },
}
