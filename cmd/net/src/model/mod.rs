use error::{DisconnectedSnafu, SsidControlSnafu, SsidLengthSnafu};
use snafu::{OptionExt, ensure};
use std::{net::IpAddr, ops::RangeInclusive};

pub use error::Error;
pub use peer::{
    Advertisement, Census, Identity, Isolation, Kind, Maker,
    Neighbor, Peer,
};
pub use request::{
    Autoconnect, ConnectedShare, DeviceAction, Outcome,
    ProfileAction, Request,
};
pub use snapshot::{NetworkTarget, Ssid};
pub use warning::{Observed, Reading, Warning};

mod error;
mod peer;
mod request;
mod snapshot;
mod warning;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Device {
    pub path: String,
    pub name: String,
    pub address: String,
    pub powered: bool,
    pub mode: String,
    pub station: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Network {
    pub path: String,
    pub device: String,
    pub name: String,
    pub security: Security,
    pub signal: Option<Signal>,
    pub connected: bool,
    pub known: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Known {
    pub path: String,
    pub name: String,
    pub security: Security,
    pub hidden: bool,
    pub autoconnect: bool,
    pub last_connected: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Security {
    Open,
    Psk,
    Enterprise,
    Wep,
    Owe,
    Unknown(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LinkState {
    Off,
    Connected,
    Roaming,
    Connecting,
    Disconnecting,
    Disconnected,
    Unavailable,
    Failed,
    Other(String),
}

#[derive(Clone, Debug, Default)]
pub struct Diagnostics {
    pub bssid: Option<String>,
    pub security: Option<String>,
    pub frequency: Option<u32>,
    pub rssi: Option<i16>,
    pub average_rssi: Option<i16>,
    pub connected_time: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct Link {
    pub device: String,
    pub state: LinkState,
    pub scanning: bool,
    pub connected: Option<String>,
    pub diagnostics: Option<Diagnostics>,
    pub addresses: Vec<String>,
    pub peers: Option<Vec<Peer>>,
    pub advertised: Vec<Advertisement>,
    pub census: Option<Census>,
    pub telemetry: Telemetry,
    pub warnings: Vec<Warning>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Telemetry {
    pub gateway: Option<IpAddr>,
    pub traffic: Option<Traffic>,
    pub latency: Option<Latency>,
}

#[derive(Clone, Copy, Debug)]
pub struct Traffic {
    pub rx_mb_per_sec: f64,
    pub tx_mb_per_sec: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Latency {
    pub rtt_ms: Option<f64>,
    pub sent: u16,
    pub received: u16,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub devices: Vec<Device>,
    pub networks: Vec<Network>,
    pub known: Vec<Known>,
    pub links: Vec<Link>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Signal {
    Dbm(i16),
    Quality(u8),
}

const SSID_BYTES: RangeInclusive<usize> = 1..=32;

pub fn validate_ssid(name: &str) -> Result<(), Error> {
    ensure!(
        SSID_BYTES.contains(&name.len()),
        SsidLengthSnafu { length: name.len() }
    );
    ensure!(!name.chars().any(char::is_control), SsidControlSnafu);
    Ok(())
}

pub const fn signal_bars(signal: Option<Signal>) -> &'static str {
    let Some(signal) = signal else {
        return "····";
    };
    match signal.level() {
        4 => "▂▄▆█",
        3 => "▂▄▆·",
        2 => "▂▄··",
        _ => "▂···",
    }
}

impl Security {
    pub fn parse(kind: &str) -> Self {
        match kind {
            "open" => Self::Open,
            "psk" => Self::Psk,
            "8021x" => Self::Enterprise,
            "wep" => Self::Wep,
            "owe" => Self::Owe,
            other => Self::Unknown(other.to_owned()),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Open => "open",
            Self::Psk => "psk",
            Self::Enterprise => "8021x",
            Self::Wep => "wep",
            Self::Owe => "owe",
            Self::Unknown(kind) => kind,
        }
    }
}

impl LinkState {
    pub fn parse(state: &str) -> Self {
        match state {
            "connected" => Self::Connected,
            "roaming" => Self::Roaming,
            "connecting" => Self::Connecting,
            "disconnecting" => Self::Disconnecting,
            "disconnected" => Self::Disconnected,
            other => Self::Other(other.to_owned()),
        }
    }

    pub const fn is_connected(&self) -> bool {
        matches!(self, Self::Connected | Self::Roaming)
    }

    pub const fn is_transition(&self) -> bool {
        matches!(
            self,
            Self::Connecting | Self::Roaming | Self::Disconnecting
        )
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Off => "off",
            Self::Connected => "connected",
            Self::Roaming => "roaming",
            Self::Connecting => "connecting",
            Self::Disconnecting => "disconnecting",
            Self::Disconnected => "disconnected",
            Self::Unavailable => "unavailable",
            Self::Failed => "failed",
            Self::Other(state) => state,
        }
    }
}

impl Link {
    pub const fn new(device: String, state: LinkState) -> Self {
        Self {
            device,
            state,
            scanning: false,
            connected: None,
            diagnostics: None,
            addresses: Vec::new(),
            peers: None,
            advertised: Vec::new(),
            census: None,
            telemetry: Telemetry {
                gateway: None,
                traffic: None,
                latency: None,
            },
            warnings: Vec::new(),
        }
    }
}

impl Network {
    pub fn require_connection<'a>(
        &self,
        connected: Option<&'a Self>,
    ) -> Result<&'a Self, Error> {
        let current = connected.filter(|network| {
            self.path == network.path
                && self.device == network.device
                && self.name == network.name
                && self.security == network.security
                && self.known == network.known
        });
        current.context(DisconnectedSnafu)
    }

    pub fn matches_profile(&self, known: &Known) -> bool {
        self.known.as_deref() == Some(known.path.as_str())
    }
}

impl Signal {
    pub const fn level(self) -> u8 {
        match self {
            Self::Dbm(-5500..=0) | Self::Quality(75..=100) => 4,
            Self::Dbm(-6700..=-5501) | Self::Quality(50..=74) => 3,
            Self::Dbm(-8000..=-6701) | Self::Quality(25..=49) => 2,
            _ => 1,
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/model.rs"]
mod tests;
