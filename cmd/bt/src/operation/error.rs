use crate::{agent, bus, model, scan};
use snafu::Snafu;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Bus { source: bus::Error },

    #[snafu(transparent)]
    Model { source: model::Error },

    #[snafu(transparent)]
    Scan { source: scan::Error },

    #[snafu(transparent)]
    Agent { source: agent::Error },

    #[snafu(display("Bluetooth adapter removed"))]
    Removed,

    #[snafu(display("device belongs to a different adapter"))]
    Foreign,

    #[snafu(display("device is blocked"))]
    Blocked,

    #[snafu(display("device name contains control characters"))]
    Control,

    #[snafu(display("invalid device path {path}"))]
    Path { path: String, source: zbus::Error },

    #[snafu(display("can't set {name}"))]
    Property {
        name: &'static str,
        source: zbus::fdo::Error,
    },

    #[snafu(display("Bluetooth {method} failed"))]
    Method {
        method: &'static str,
        source: zbus::Error,
    },

    #[snafu(display("operation canceled"))]
    Canceled,

    #[snafu(display("operation timed out"))]
    TimedOut,
}
