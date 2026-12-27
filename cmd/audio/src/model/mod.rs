mod error;

use error::{Error, TargetFormatSnafu, TargetIdSnafu};
use snafu::{OptionExt, ResultExt};
use std::{fmt, str::FromStr};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Target {
    Output(u32),
    Input(u32),
    Playback(u32),
    Capture(u32),
}

#[derive(Clone, Debug)]
pub struct Controls {
    pub target: Target,
    pub label: String,
    pub volume: Option<u32>,
    pub writable: bool,
    pub muted: bool,
}

#[derive(Clone, Debug)]
pub struct Choice {
    pub name: String,
    pub label: String,
    pub available: bool,
    pub active: bool,
}

#[derive(Clone, Debug)]
pub struct Device {
    pub controls: Controls,
    pub name: String,
    pub default: bool,
    pub card: Option<u32>,
    pub ports: Vec<Choice>,
    pub details: String,
}

#[derive(Clone, Debug)]
pub struct Application {
    pub controls: Controls,
    pub device: u32,
    pub media: String,
    pub paused: bool,
}

#[derive(Clone, Debug)]
pub struct Card {
    pub id: u32,
    pub label: String,
    pub profiles: Vec<Choice>,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub server: String,
    pub outputs: Vec<Device>,
    pub inputs: Vec<Device>,
    pub applications: Vec<Application>,
    pub cards: Vec<Card>,
}

#[derive(Clone, Debug)]
pub enum Action {
    Volume(Target, u32),
    Mute(Target, bool),
    Default { target: Target, move_streams: bool },
    Move { stream: Target, device: u32 },
    Port(Target, String),
    Profile(u32, String),
    Record(Option<String>),
    Stop,
    Play,
    Discard,
    Refresh,
    Restart,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Recording {
    pub capturing: bool,
    pub playing: bool,
    pub seconds: f64,
    pub peak: u16,
}

impl Target {
    pub const fn id(self) -> u32 {
        match self {
            Self::Output(id)
            | Self::Input(id)
            | Self::Playback(id)
            | Self::Capture(id) => id,
        }
    }

    pub const fn is_output(self) -> bool {
        matches!(self, Self::Output(_) | Self::Playback(_))
    }

    pub const fn is_device(self) -> bool {
        matches!(self, Self::Output(_) | Self::Input(_))
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self {
            Self::Output(_) => "out",
            Self::Input(_) => "in",
            Self::Playback(_) => "play",
            Self::Capture(_) => "rec",
        };
        write!(f, "{kind}:{}", self.id())
    }
}

impl FromStr for Target {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (kind, id) =
            text.split_once(':').context(TargetFormatSnafu)?;
        let id = id.parse().context(TargetIdSnafu)?;
        match kind {
            "out" => Ok(Self::Output(id)),
            "in" => Ok(Self::Input(id)),
            "play" => Ok(Self::Playback(id)),
            "rec" => Ok(Self::Capture(id)),
            _ => TargetFormatSnafu.fail(),
        }
    }
}

impl Snapshot {
    pub fn devices(&self, target: Target) -> &[Device] {
        if target.is_output() {
            &self.outputs
        } else {
            &self.inputs
        }
    }

    pub fn device(&self, target: Target) -> Option<&Device> {
        self.devices(target)
            .iter()
            .find(|device| device.controls.target == target)
    }

    pub fn controls(&self, target: Target) -> Option<&Controls> {
        if target.is_device() {
            return self
                .device(target)
                .map(|device| &device.controls);
        }
        self.applications
            .iter()
            .find(|app| app.controls.target == target)
            .map(|app| &app.controls)
    }

    pub fn destination(&self, app: &Application) -> String {
        self.devices(app.controls.target)
            .iter()
            .find(|device| device.controls.target.id() == app.device)
            .map_or_else(
                || format!("#{}", app.device),
                |device| device.controls.label.clone(),
            )
    }
}
