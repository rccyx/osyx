use crate::bus;
use snafu::Snafu;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Bus { source: bus::Error },

    #[snafu(display("scan duration must be 1 to 120 seconds"))]
    Duration,

    #[snafu(display("can't start Bluetooth discovery"))]
    Start { source: zbus::Error },

    #[snafu(display("can't stop Bluetooth discovery"))]
    Stop { source: zbus::Error },
}
