use error::{EntrySnafu, SuppliesSnafu};
use snafu::ResultExt;
use std::{fs, path::Path, time::Duration};

pub use capacity::{Capacity, Unit};
pub use error::Error;

mod capacity;
mod error;
mod readings;
#[cfg(test)]
#[path = "../../tests/unit/power.rs"]
mod tests;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Charging,
    Discharging,
    Full,
    NotCharging,
    Unknown,
}

#[derive(Clone, Debug)]
pub struct Battery {
    pub id: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub status: Status,
    pub percent: Option<f64>,
    pub health: Option<f64>,
    pub capacity: Capacity,
    pub voltage: Option<f64>,
    pub current: Option<f64>,
    pub power: Option<f64>,
    pub temperature: Option<f64>,
    pub cycles: Option<String>,
    pub remaining: Option<Duration>,
}

#[derive(Debug, Default)]
pub struct Snapshot {
    pub batteries: Vec<Battery>,
    pub external: Option<bool>,
}

pub fn read(root: &Path) -> Result<Snapshot, Error> {
    let supplies =
        fs::read_dir(root).context(SuppliesSnafu { path: root })?;
    let mut snapshot = Snapshot::default();
    for entry in supplies {
        let path = entry.context(EntrySnafu { path: root })?.path();
        _supply(&mut snapshot, &path);
    }
    snapshot
        .batteries
        .sort_by(|left, right| left.id.cmp(&right.id));
    Ok(snapshot)
}

fn _supply(snapshot: &mut Snapshot, path: &Path) {
    let Some(kind) = readings::text(path, "type") else {
        return;
    };
    if kind == "Battery" {
        if readings::text(path, "present").as_deref() != Some("0") {
            snapshot.batteries.push(_battery(path));
        }
        return;
    }
    if let Some(online) = readings::positive(path, "online") {
        snapshot.external =
            Some(snapshot.external.unwrap_or(false) || online > 0.0);
    }
}

fn _battery(path: &Path) -> Battery {
    let status = match readings::text(path, "status").as_deref() {
        Some("Charging") => Status::Charging,
        Some("Discharging") => Status::Discharging,
        Some("Full") => Status::Full,
        Some("Not charging") => Status::NotCharging,
        _ => Status::Unknown,
    };
    let measurement = capacity::read(path, status);
    let voltage = readings::micro(path, "voltage_now");
    let current = readings::current(path);
    let power = readings::power(path);
    Battery {
        id: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        manufacturer: readings::text(path, "manufacturer"),
        model: readings::text(path, "model_name"),
        status,
        percent: measurement.percent,
        health: measurement.health,
        capacity: measurement.capacity,
        voltage,
        current,
        power,
        temperature: readings::number(path, "temp")
            .map(|value| value / 10.0),
        cycles: readings::text(path, "cycle_count")
            .filter(|text| text.parse::<u32>().is_ok()),
        remaining: measurement.remaining,
    }
}

impl Status {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Charging => "Charging",
            Self::Discharging => "Discharging",
            Self::Full => "Full",
            Self::NotCharging => "Not charging",
            Self::Unknown => "Unknown",
        }
    }
}
