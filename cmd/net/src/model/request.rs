use super::{
    Device, Error, Known, Network, error::NotConnectedSnafu,
};
use crate::qr::Code;
use snafu::OptionExt;
use std::path::PathBuf;

pub enum Request {
    // boxed so a profile request isn't padded to a device request's size
    Device {
        device: Box<Device>,
        action: DeviceAction,
    },
    Profile(ProfileAction),
}

pub enum DeviceAction {
    Scan,
    Connect(Network),
    ConnectSaved(Known),
    Hidden(String),
    Disconnect(Option<Network>),
    Power(bool),
    Share(ConnectedShare),
}

pub enum ProfileAction {
    Forget(Known),
    Autoconnect(Autoconnect),
    Share(Known),
}

pub struct Autoconnect {
    pub known: Known,
    pub enabled: bool,
}

pub struct ConnectedShare {
    pub selected: Option<Network>,
    pub directory: Option<PathBuf>,
}

pub enum Outcome {
    Scanned,
    Connected { name: String },
    Disconnected,
    Power(bool),
    Forgot { name: String },
    Autoconnect(bool),
    Qr(Code),
}

impl ConnectedShare {
    pub fn network<'a>(
        &self,
        connected: Option<&'a Network>,
    ) -> Result<&'a Network, Error> {
        if let Some(selected) = &self.selected {
            return selected.require_connection(connected);
        }
        connected.context(NotConnectedSnafu)
    }
}

impl Request {
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Device { action, .. } => action.label(),
            Self::Profile(ProfileAction::Forget(_)) => {
                "Forgetting network"
            }
            Self::Profile(ProfileAction::Autoconnect(_)) => {
                "Updating autoconnect"
            }
            Self::Profile(ProfileAction::Share(_)) => "Preparing QR",
        }
    }

    pub const fn cancelable(&self) -> bool {
        matches!(
            self,
            Self::Device {
                action: DeviceAction::Scan
                    | DeviceAction::Connect(_)
                    | DeviceAction::ConnectSaved(_)
                    | DeviceAction::Hidden(_),
                ..
            }
        )
    }
}

impl DeviceAction {
    const fn label(&self) -> &'static str {
        match self {
            Self::Scan => "Scanning",
            Self::Connect(_)
            | Self::ConnectSaved(_)
            | Self::Hidden(_) => "Connecting",
            Self::Disconnect(_) => "Disconnecting",
            Self::Power(true) => "Enabling Wi-Fi",
            Self::Power(false) => "Disabling Wi-Fi",
            Self::Share(_) => "Preparing QR",
        }
    }
}
