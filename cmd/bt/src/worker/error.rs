use crate::bus;
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Bus { source: bus::Error },

    #[snafu(display("can't start the Bluetooth runtime"))]
    Runtime { source: io::Error },

    #[snafu(display("can't start the Bluetooth worker"))]
    Spawn { source: io::Error },

    #[snafu(display("Bluetooth operation already running"))]
    Busy,

    #[snafu(display("Bluetooth worker unavailable"))]
    Unavailable,

    #[snafu(display("Bluetooth worker stopped"))]
    Stopped,

    #[snafu(display("can't watch BlueZ signals"))]
    Signals { source: zbus::Error },

    #[snafu(display("BlueZ signal stream closed"))]
    Closed,
}
