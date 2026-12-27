use std::{
    collections::HashMap,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use zbus::{OwnedObjectPath, OwnedVariant};

#[cfg(test)]
#[path = "../tests/unit/model.rs"]
mod tests;

pub type Properties = HashMap<String, OwnedVariant>;

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, clap::ValueEnum,
)]
pub enum Kind {
    #[default]
    Service,
    Timer,
    Socket,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Scope {
    #[default]
    System,
    User,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, clap::ValueEnum)]
pub enum Action {
    Start,
    Stop,
    Restart,
    Reload,
    Enable,
    Disable,
    EnableNow,
    DisableNow,
    Mask,
    Unmask,
    ResetFailed,
}

#[derive(Clone, Debug)]
pub struct Unit {
    pub name: String,
    pub description: String,
    pub load: String,
    pub active: String,
    pub sub: String,
    pub startup: String,
    pub path: Option<OwnedObjectPath>,
    pub file: Option<String>,
    pub next: Option<u64>,
    pub stats: Stats,
}

#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub cpu_time: Option<u64>,
    pub cpu_rate: Option<u64>,
    pub memory: Option<u64>,
    pub peak: Option<u64>,
    pub tasks: Option<u64>,
    pub read: Option<u64>,
    pub written: Option<u64>,
}

#[derive(Clone, Copy)]
pub struct Sample<'a> {
    pub previous: &'a Stats,
    pub elapsed: Duration,
}

#[derive(Debug, Default)]
pub struct Detail {
    pub overview: Vec<String>,
    pub processes: Vec<String>,
    pub dependencies: Vec<String>,
    pub files: Vec<String>,
}

impl Scope {
    pub const fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::User => "User",
        }
    }
}

impl Kind {
    pub const fn suffix(self) -> &'static str {
        match self {
            Self::Service => ".service",
            Self::Timer => ".timer",
            Self::Socket => ".socket",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Service => "Services",
            Self::Timer => "Timers",
            Self::Socket => "Sockets",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Service => Self::Timer,
            Self::Timer => Self::Socket,
            Self::Socket => Self::Service,
        }
    }
}

impl Action {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Start => "Start",
            Self::Stop => "Stop",
            Self::Restart => "Restart",
            Self::Reload => "Reload",
            Self::Enable => "Enable",
            Self::Disable => "Disable",
            Self::EnableNow => "Enable and start",
            Self::DisableNow => "Disable and stop",
            Self::Mask => "Mask",
            Self::Unmask => "Unmask",
            Self::ResetFailed => "Reset failed",
        }
    }

    pub const fn review(self) -> bool {
        matches!(
            self,
            Self::Stop
                | Self::Restart
                | Self::DisableNow
                | Self::Mask
        )
    }
}

impl Unit {
    pub fn installed(name: String, startup: String) -> Self {
        Self {
            name,
            startup,
            description: String::new(),
            load: "not loaded".into(),
            active: "unloaded".into(),
            sub: String::new(),
            path: None,
            file: None,
            next: None,
            stats: Stats::default(),
        }
    }

    pub fn extension(&self) -> &str {
        self.name
            .rsplit_once('.')
            .map_or("", |(_, extension)| extension)
    }

    pub fn state(&self) -> &str {
        match (self.active.as_str(), self.sub.as_str()) {
            ("active", "running") => "Running",
            ("active", "exited") => "Exited",
            ("active", "waiting") => "Waiting",
            ("active", "listening") => "Listening",
            ("active", _) => "Active",
            ("inactive", _) => "Inactive",
            ("failed", _) => "Failed",
            ("activating", _) => "Starting",
            ("deactivating", _) => "Stopping",
            ("reloading", _) => "Reloading",
            ("unloaded", _) => "Not loaded",
            (state, _) => state,
        }
    }

    pub fn actions(&self) -> Vec<Action> {
        let active = self.active == "active";
        if self.startup == "masked"
            || self.startup == "masked-runtime"
        {
            return [
                active.then_some(Action::Stop),
                Some(Action::Unmask),
            ]
            .into_iter()
            .flatten()
            .collect();
        }
        let mut actions = vec![];
        if active {
            actions.extend([
                Action::Stop,
                Action::Restart,
                Action::Reload,
            ]);
        } else if !self.name.contains("@.") {
            actions.push(Action::Start);
        }
        match self.startup.as_str() {
            "enabled" | "enabled-runtime" => {
                actions.extend([Action::Disable, Action::DisableNow]);
            }
            "disabled" => {
                actions.extend([Action::Enable, Action::EnableNow]);
            }
            _ => (),
        }
        actions.push(Action::Mask);
        if self.active == "failed" {
            actions.push(Action::ResetFailed);
        }
        actions
    }
}

impl Stats {
    pub fn read(props: &Properties) -> Self {
        Self {
            cpu_time: counter(props, "CPUUsageNSec"),
            memory: counter(props, "MemoryCurrent"),
            peak: counter(props, "MemoryPeak"),
            tasks: counter(props, "TasksCurrent"),
            read: counter(props, "IOReadBytes"),
            written: counter(props, "IOWriteBytes"),
            cpu_rate: None,
        }
    }

    pub fn sample(&mut self, sample: Sample<'_>) {
        let Sample { previous, elapsed } = sample;
        self.cpu_rate = self
            .cpu_time
            .zip(previous.cpu_time)
            .and_then(|(now, before)| {
                let delta = u128::from(now.checked_sub(before)?);
                let rate = delta
                    .saturating_mul(10_000)
                    .checked_div(elapsed.as_nanos())?;
                u64::try_from(rate).ok()
            });
    }

    pub fn cpu(&self) -> String {
        self.cpu_rate.map_or_else(
            || "-".into(),
            |rate| format!("{}.{:02}%", rate / 100, rate % 100),
        )
    }
}

pub fn property<T: TryFrom<OwnedVariant>>(
    props: &Properties,
    key: &str,
) -> Option<T> {
    T::try_from(props.get(key)?.try_clone().ok()?).ok()
}

pub fn counter(props: &Properties, key: &str) -> Option<u64> {
    property::<u64>(props, key).filter(|value| *value != u64::MAX)
}

pub fn bytes(value: Option<u64>) -> String {
    let Some(size) = value else { return "-".into() };
    for (factor, suffix) in
        [(1_000_000_000, "GB"), (1_000_000, "MB"), (1000, "KB")]
    {
        if size >= factor {
            return format!(
                "{}.{:01} {suffix}",
                size.checked_div(factor).unwrap_or_default(),
                size.checked_rem(factor)
                    .and_then(|rem| rem.checked_div(factor / 10))
                    .unwrap_or_default()
            );
        }
    }
    format!("{size} B")
}

pub fn duration(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = seconds / 3600 % 24;
    let minutes = seconds / 60 % 60;
    let seconds = seconds % 60;
    if days > 0 {
        return format!("{days}d {hours}h {minutes}m");
    }
    if hours > 0 {
        return format!("{hours}h {minutes}m {seconds}s");
    }
    format!("{minutes}m {seconds}s")
}

pub fn epoch_us() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|value| u64::try_from(value.as_micros()).ok())
        .unwrap_or_default()
}

pub fn unit_name(name: &str) -> String {
    if [".service", ".timer", ".socket"]
        .iter()
        .any(|suffix| name.ends_with(suffix))
    {
        name.into()
    } else {
        format!("{name}.service")
    }
}
