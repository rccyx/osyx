use nix::errno::Errno;
use snafu::Snafu;
use std::{io, num::TryFromIntError};
use wayland_client::{
    ConnectError, DispatchError, WEnum,
    backend::WaylandError,
    globals::{BindError, GlobalError},
    protocol::{wl_output, wl_shm::Format},
};
use wayland_protocols::ext::image_copy_capture::v1::client::{
    ext_image_copy_capture_frame_v1::FailureReason,
};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("Wayland session unavailable"))]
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

    #[snafu(display("no monitor available"))]
    NoMonitor,

    #[snafu(display("monitor position unavailable"))]
    Position,

    #[snafu(display("monitor size unavailable"))]
    Size,

    #[snafu(display("monitor scale {factor} is invalid"))]
    Scale { factor: i32 },

    #[snafu(display("monitor is empty"))]
    EmptyMonitor,

    #[snafu(display("unsupported output transform {value:?}"))]
    Transform { value: WEnum<wl_output::Transform> },

    #[snafu(display(
        "compositor has no supported Wayland screen capture protocol"
    ))]
    Unsupported,

    #[snafu(display(
        "compositor only advertises unsupported capture buffers"
    ))]
    UnsupportedBuffers,

    #[snafu(display(
        "compositor offered no supported capture format"
    ))]
    NoFormat,

    #[snafu(display("compositor didn't offer shared memory"))]
    NoShm,

    #[snafu(display("unsupported Wayland pixel format {format:?}"))]
    PixelFormat { format: Format },

    #[snafu(display("capture is empty"))]
    Empty,

    #[snafu(display("capture stride is narrower than a row"))]
    Stride,

    #[snafu(display("capture buffer exceeds 512 MiB"))]
    TooLarge,

    #[snafu(display("capture size is out of range"))]
    Range { source: TryFromIntError },

    #[snafu(display("can't create the capture buffer"))]
    Memfd { source: Errno },

    #[snafu(display("can't size the capture buffer"))]
    Resize { source: io::Error },

    #[snafu(display("can't read the capture buffer"))]
    Copy { source: io::Error },

    #[snafu(display("capture buffer missing"))]
    NoBuffer,

    #[snafu(display("no captured frame yet"))]
    NoFrame,

    #[snafu(display("monitor mode changed during recording"))]
    ModeChanged,

    #[snafu(display("recorded monitor disconnected"))]
    Disconnected,

    #[snafu(display("Wayland capture timed out"))]
    Timeout,

    #[snafu(display("Wayland capture session stopped"))]
    Stopped,

    #[snafu(display("Wayland capture failed: {reason:?}"))]
    Failed { reason: WEnum<FailureReason> },

    #[snafu(display("Wayland screen copy failed"))]
    CopyFailed,
}
