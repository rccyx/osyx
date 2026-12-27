use crate::geometry;
use nix::errno::Errno;
use snafu::Snafu;
use std::{io, num::TryFromIntError};
use wayland_client::{
    ConnectError, DispatchError,
    backend::WaylandError,
    globals::{BindError, GlobalError},
};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display(
        "Wayland session unavailable for region selection"
    ))]
    Connect { source: ConnectError },

    #[snafu(display("can't read the Wayland registry"))]
    Registry { source: GlobalError },

    #[snafu(display("compositor doesn't offer {interface}"))]
    Bind {
        interface: &'static str,
        source: BindError,
    },

    #[snafu(display("Wayland event dispatch failed"))]
    Dispatch { source: DispatchError },

    #[snafu(display("can't flush the Wayland connection"))]
    Flush { source: WaylandError },

    #[snafu(display("can't read from the Wayland connection"))]
    Read { source: WaylandError },

    #[snafu(display("can't poll the Wayland socket"))]
    Poll { source: Errno },

    #[snafu(display("selection canvas is empty"))]
    Canvas,

    #[snafu(display("selection canvas exceeds 512 MiB"))]
    TooLarge,

    #[snafu(display("selection geometry is out of range"))]
    Range { source: TryFromIntError },

    #[snafu(display(
        "preview pixel lies outside the captured frame"
    ))]
    Pixel,

    #[snafu(display("can't create the selection buffer"))]
    Memfd { source: Errno },

    #[snafu(display("can't write the selection buffer"))]
    Write { source: io::Error },

    #[snafu(transparent)]
    Geometry { source: geometry::Error },
}
