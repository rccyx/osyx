use super::{bus, flow, iwd, nm};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Bus { source: bus::Error },

    #[snafu(transparent)]
    Flow { source: flow::Error },

    #[snafu(transparent)]
    Iwd { source: iwd::Error },

    #[snafu(transparent)]
    Nm { source: nm::Error },

    #[snafu(display("can't start the Wi-Fi runtime"))]
    Runtime { source: io::Error },

    #[snafu(display("can't start the Wi-Fi worker"))]
    Spawn { source: io::Error },

    #[snafu(display("Wi-Fi operation already running"))]
    Busy,

    #[snafu(display("Wi-Fi worker stopped"))]
    Stopped,
}

impl Error {
    // the person asked for it to stop, so it isn't reported as a failure
    pub const fn canceled(&self) -> bool {
        match self {
            Self::Flow { source } => source.canceled(),
            Self::Iwd { source } => source.canceled(),
            Self::Nm { source } => source.canceled(),
            Self::Bus { .. }
            | Self::Runtime { .. }
            | Self::Spawn { .. }
            | Self::Busy
            | Self::Stopped => false,
        }
    }
}
