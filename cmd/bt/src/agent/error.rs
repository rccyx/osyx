use crate::bus;
use snafu::Snafu;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Bus { source: bus::Error },

    #[snafu(display("can't export the Bluetooth pairing agent"))]
    Export { source: zbus::Error },

    #[snafu(display("invalid pairing agent path"))]
    Path { source: zbus::Error },

    #[snafu(display("can't {action} the Bluetooth pairing agent"))]
    Manager {
        action: &'static str,
        source: zbus::Error,
    },

    #[snafu(display("can't remove the Bluetooth pairing agent"))]
    Remove { source: zbus::Error },
}
