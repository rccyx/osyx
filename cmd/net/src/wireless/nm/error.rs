use crate::{
    model::{self, Security},
    qr,
    wireless::{bus, flow},
};
use snafu::Snafu;
use std::{io, process::ExitStatus};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Bus { source: bus::Error },

    #[snafu(transparent)]
    Flow { source: flow::Error },

    #[snafu(transparent)]
    Model { source: model::Error },

    #[snafu(transparent)]
    Qr { source: qr::Error },

    #[snafu(display("NetworkManager {method} failed"))]
    Call {
        method: &'static str,
        source: zbus::Error,
    },

    #[snafu(display("can't reach the D-Bus daemon"))]
    Daemon { source: zbus::Error },

    #[snafu(display("invalid D-Bus name {name}"))]
    Name {
        name: String,
        #[snafu(source(from(zbus::Error, Box::new)))]
        source: Box<zbus::Error>,
    },

    #[snafu(display(
        "can't check whether NetworkManager is running"
    ))]
    Owner { source: zbus::fdo::Error },

    #[snafu(display("can't set {name}"))]
    Set {
        name: &'static str,
        source: zbus::fdo::Error,
    },

    #[snafu(display("invalid NetworkManager object path {path}"))]
    Path {
        path: String,
        #[snafu(source(from(zbus::Error, Box::new)))]
        source: Box<zbus::Error>,
    },

    #[snafu(display("can't encode a NetworkManager setting"))]
    Encode { source: zbus::Error },

    #[snafu(display("can't read {interface} properties at {path}"))]
    Properties {
        interface: &'static str,
        path: String,
        #[snafu(source(from(zbus::Error, Box::new)))]
        source: Box<zbus::Error>,
    },

    #[snafu(display(
        "wireless interface changed, refresh and retry"
    ))]
    InterfaceChanged,

    #[snafu(display("saved Wi-Fi profile changed, refresh first"))]
    ProfileChanged,

    #[snafu(display("saved Wi-Fi profile disappeared"))]
    ProfileGone,

    #[snafu(display("Wi-Fi profile is no longer saved"))]
    Unsaved,

    #[snafu(display(
        "NetworkManager connection settings are missing"
    ))]
    NoConnectionSettings,

    #[snafu(display("active Wi-Fi profile is unavailable"))]
    NoActiveProfile,

    #[snafu(display("Wi-Fi password is unavailable"))]
    NoSecret,

    #[snafu(display("--state-dir applies to iwd profiles"))]
    StateDirectory,

    #[snafu(display(
        concat!(
            "NetworkManager only exposes a global Wi-Fi switch, ",
            "net needs exactly one managed Wi-Fi interface",
        )
    ))]
    GlobalSwitch,

    #[snafu(display("Wi-Fi radio didn't reach the requested state"))]
    PowerMismatch,

    #[snafu(display("select an enabled Wi-Fi station"))]
    NotStation,

    #[snafu(display("network belongs to a different interface"))]
    ForeignNetwork,

    #[snafu(display("network changed, scan again"))]
    NetworkChanged,

    #[snafu(display("connected network changed, try again"))]
    ConnectedChanged,

    #[snafu(display(
        "a saved profile already exists for this SSID, select it in Saved"
    ))]
    SavedExists,

    #[snafu(display(
        "configure a saved NetworkManager profile for {} networks",
        security.as_str()
    ))]
    Unsupported { security: Security },

    #[snafu(display(
        "hidden SSID didn't appear in the directed scan"
    ))]
    HiddenMissing,

    #[snafu(display(
        "NetworkManager deactivated the Wi-Fi connection"
    ))]
    Deactivated,

    #[snafu(display("connected, but can't save the Wi-Fi profile"))]
    Save { source: zbus::Error },

    #[snafu(display(
        "connection failed and the activation couldn't be rolled back ({})",
        ::tui::error_chain(&**rollback)
    ))]
    Rollback {
        source: Box<Self>,
        rollback: Box<Self>,
    },

    #[snafu(display("can't run nmcli"))]
    Nmcli { source: io::Error },

    #[snafu(display("nmcli exited {status}: {stderr}"))]
    NmcliFailed { status: ExitStatus, stderr: String },
}

impl Error {
    pub const fn canceled(&self) -> bool {
        matches!(self, Self::Flow { source } if source.canceled())
    }
}
