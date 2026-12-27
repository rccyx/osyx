use snafu::Snafu;
use std::{
    io,
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
    time::SystemTimeError,
};
use tokio::{task::JoinError, time::error::Elapsed};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't list interface addresses"))]
    Addresses { source: nix::Error },

    #[snafu(display("can't open a UDP socket on {address}"))]
    Socket {
        address: Ipv4Addr,
        source: io::Error,
    },

    #[snafu(display("can't probe {target}"))]
    Probe {
        target: SocketAddr,
        source: io::Error,
    },

    #[snafu(display("can't read SSDP replies"))]
    Replies { source: io::Error },

    #[snafu(display("can't fetch {location}"))]
    Fetch { location: String, source: io::Error },

    #[snafu(display("{location} took too long to answer"))]
    Stalled { location: String, source: Elapsed },

    #[snafu(display("can't read the maker list {}", path.display()))]
    Registry { path: PathBuf, source: io::Error },

    #[snafu(display(
        "line {line} of the maker list {} isn't a known format",
        path.display()
    ))]
    Entry { path: PathBuf, line: usize },

    #[snafu(display("a device lookup task failed"))]
    Task { source: JoinError },

    #[snafu(display("can't read {}", path.display()))]
    History { path: PathBuf, source: io::Error },

    #[snafu(display("{} isn't a device history", path.display()))]
    Format {
        path: PathBuf,
        source: serde_json::Error,
    },

    #[snafu(display("can't encode the device history"))]
    Encode { source: serde_json::Error },

    #[snafu(display("can't save {}", path.display()))]
    Save { path: PathBuf, source: io::Error },

    #[snafu(display(
        "no state directory, set XDG_STATE_HOME or HOME"
    ))]
    NoStateDirectory,

    #[snafu(display("the system clock is before 1970"))]
    Clock { source: SystemTimeError },
}
