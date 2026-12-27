use super::{Status, readings};
use std::{path::Path, time::Duration};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Unit {
    MilliampHours,
    WattHours,
}

#[derive(Clone, Debug)]
pub struct Capacity {
    pub unit: Unit,
    pub now: Option<f64>,
    pub full: Option<f64>,
    pub design: Option<f64>,
}

#[derive(Clone, Copy)]
struct Rate {
    status: Status,
    value: Option<f64>,
}

pub(super) struct Measurement {
    pub capacity: Capacity,
    pub percent: Option<f64>,
    pub health: Option<f64>,
    pub remaining: Option<Duration>,
}

pub(super) fn read(path: &Path, status: Status) -> Measurement {
    let charge = _capacity(path, Unit::MilliampHours);
    let energy = _capacity(path, Unit::WattHours);
    let percent = readings::positive(path, "capacity")
        .filter(|value| *value <= 100.0)
        .or_else(|| _ratio(charge.now, charge.full))
        .or_else(|| _ratio(energy.now, energy.full))
        .map(|value| value.clamp(0.0, 100.0));
    let health = _ratio(charge.full, charge.design)
        .or_else(|| _ratio(energy.full, energy.design));
    let remaining = _remaining(path, status)
        .or_else(|| {
            _estimate(
                &charge,
                Rate {
                    status,
                    value: readings::current(path)
                        .map(|value| value * 1_000.0),
                },
            )
        })
        .or_else(|| {
            _estimate(
                &energy,
                Rate {
                    status,
                    value: readings::power(path),
                },
            )
        });
    let capacity = if charge.now.is_some()
        || charge.full.is_some()
        || charge.design.is_some()
    {
        charge
    } else {
        energy
    };
    Measurement {
        capacity,
        percent,
        health,
        remaining,
    }
}

fn _capacity(path: &Path, unit: Unit) -> Capacity {
    let (prefix, divisor) = match unit {
        Unit::MilliampHours => ("charge", 1_000.0),
        Unit::WattHours => ("energy", 1_000_000.0),
    };
    let read = |suffix| {
        readings::positive(path, &format!("{prefix}_{suffix}"))
            .map(|value| value / divisor)
    };
    Capacity {
        unit,
        now: read("now"),
        full: read("full"),
        design: read("full_design"),
    }
}

fn _ratio(value: Option<f64>, reference: Option<f64>) -> Option<f64> {
    let reference = reference.filter(|value| *value > 0.0)?;
    Some(value? / reference * 100.0).filter(|value| value.is_finite())
}

fn _remaining(path: &Path, status: Status) -> Option<Duration> {
    let field = match status {
        Status::Charging => "time_to_full_now",
        Status::Discharging => "time_to_empty_now",
        _ => return None,
    };
    let seconds = readings::positive(path, field)
        .filter(|value| *value > 0.0)?;
    Duration::try_from_secs_f64(seconds).ok()
}

fn _estimate(capacity: &Capacity, rate: Rate) -> Option<Duration> {
    let Rate { status, value } = rate;
    let rate = value.filter(|value| *value > 0.0)?;
    let remaining = match status {
        Status::Charging => (capacity.full? - capacity.now?).max(0.0),
        Status::Discharging => capacity.now?,
        _ => return None,
    };
    Duration::try_from_secs_f64(remaining / rate * 3_600.0).ok()
}
