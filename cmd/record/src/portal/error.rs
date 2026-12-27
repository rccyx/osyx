use crate::source::FrameError;
use ::pipewire as pw;
use pw::spa;
use snafu::Snafu;
use spa::param::video::VideoFormat;
use std::{io, num::TryFromIntError, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't start the portal runtime"))]
    Runtime { source: io::Error },

    #[snafu(display("can't reach the session bus"))]
    Bus { source: zbus::Error },

    #[snafu(display("can't reach the screen cast portal"))]
    Portal { source: zbus::Error },

    #[snafu(display("can't read the portal {name} property"))]
    Property {
        name: &'static str,
        source: zbus::Error,
    },

    #[snafu(display("portal doesn't support an embedded cursor"))]
    Cursor,

    #[snafu(display("D-Bus unique name unavailable"))]
    UniqueName,

    #[snafu(display("can't call portal {method}"))]
    Request {
        method: &'static str,
        source: zbus::Error,
    },

    #[snafu(display(
        "portal returned an unexpected {method} request path"
    ))]
    UnexpectedPath { method: &'static str },

    #[snafu(display("can't read the portal {method} response"))]
    Response {
        method: &'static str,
        source: zbus::Error,
    },

    #[snafu(display(
        "portal response stream closed during {method}"
    ))]
    Closed { method: &'static str },

    #[snafu(display(
        "portal {method} request failed with status {status}"
    ))]
    Rejected { method: &'static str, status: u32 },

    #[snafu(display("portal session handle missing"))]
    SessionHandle,

    #[snafu(display("portal session handle isn't an object path"))]
    SessionPath { source: zbus::Error },

    #[snafu(display("portal returned no screen streams"))]
    NoStreams,

    #[snafu(display("invalid portal stream list"))]
    StreamList,

    #[snafu(display("portal stream has no node ID"))]
    NoNode,

    #[snafu(display("portal restore token isn't a string"))]
    TokenValue { source: zbus::Error },

    #[snafu(display("can't read the restore token {}", path.display()))]
    ReadToken { path: PathBuf, source: io::Error },

    #[snafu(display("can't write the restore token {}", path.display()))]
    WriteToken { path: PathBuf, source: io::Error },

    #[snafu(display("can't remove the restore token {}", path.display()))]
    RemoveToken { path: PathBuf, source: io::Error },

    #[snafu(display("can't open the PipeWire remote"))]
    Remote { source: zbus::Error },

    #[snafu(display("can't close the portal session"))]
    Close { source: zbus::Error },

    #[snafu(display("can't start PipeWire"))]
    Init { source: pw::Error },

    #[snafu(display(
        "can't connect to the portal's PipeWire remote"
    ))]
    Connect { source: pw::Error },

    #[snafu(display("can't create the PipeWire stream"))]
    Stream { source: pw::Error },

    #[snafu(display("can't listen to the PipeWire stream"))]
    Listener { source: pw::Error },

    #[snafu(display("can't connect the PipeWire stream"))]
    ConnectStream { source: pw::Error },

    #[snafu(display("can't serialize PipeWire video formats"))]
    Serialize {
        source: spa::pod::serialize::GenError,
    },

    #[snafu(display("invalid PipeWire format pod"))]
    Pod,

    #[snafu(display("can't parse the PipeWire video format"))]
    Format { source: spa::utils::result::Error },

    #[snafu(display("PipeWire event loop failed ({count})"))]
    Loop { count: i32 },

    #[snafu(display("PipeWire stream failed: {reason}"))]
    StreamFailed { reason: String },

    #[snafu(display("PipeWire screen stream disconnected"))]
    Disconnected,

    #[snafu(display("PipeWire produced no screen frames"))]
    NoFrames,

    #[snafu(display("PipeWire buffer geometry is out of range"))]
    Range { source: TryFromIntError },

    #[snafu(display("invalid PipeWire video geometry"))]
    Geometry,

    #[snafu(display("invalid PipeWire video buffer"))]
    Buffer,

    #[snafu(display("PipeWire video buffer isn't CPU-mappable"))]
    Unmapped,

    #[snafu(display("truncated PipeWire video buffer"))]
    Truncated,

    #[snafu(display("unsupported PipeWire video format {format:?}"))]
    VideoFormat { format: VideoFormat },

    #[snafu(transparent)]
    Frame { source: FrameError },
}
