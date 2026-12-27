use super::{Status, Unit, read};
use crate::fixture::{Fixture, Supply};
use std::{error::Error, time::Duration};

type Outcome = Result<(), Box<dyn Error>>;

#[test]
fn charge_batteries_report_mah_health_and_remaining_time() -> Outcome
{
    let fixture = Fixture::new()?;
    fixture.supply(Supply {
        id: "PACK7",
        fields: &[
            ("type", "Battery"),
            ("status", "Discharging"),
            ("manufacturer", "Example maker"),
            ("model_name", "Example pack"),
            ("charge_now", "2000000"),
            ("charge_full", "4000000"),
            ("charge_full_design", "5000000"),
            ("current_now", "-1000000"),
            ("voltage_now", "12000000"),
            ("temp", "325"),
        ],
    })?;
    let snapshot = read(fixture.root())?;
    let battery =
        snapshot.batteries.first().ok_or("battery missing")?;
    assert_eq!(battery.status, Status::Discharging);
    assert_eq!(battery.capacity.unit, Unit::MilliampHours);
    for (observed, expected) in [
        (battery.capacity.now, 2000.0),
        (battery.percent, 50.0),
        (battery.health, 80.0),
        (battery.power, 12.0),
        (battery.temperature, 32.5),
    ] {
        assert!(
            (observed.ok_or("measurement missing")? - expected).abs()
                < 0.001
        );
    }
    assert_eq!(battery.remaining, Some(Duration::from_hours(2)));
    Ok(())
}

#[test]
fn energy_batteries_keep_wh_and_estimate_time_to_full() -> Outcome {
    let fixture = Fixture::new()?;
    fixture.supply(Supply {
        id: "internal-pack",
        fields: &[
            ("type", "Battery"),
            ("status", "Charging"),
            ("energy_now", "24000000"),
            ("energy_full", "48000000"),
            ("energy_full_design", "60000000"),
            ("power_now", "12000000"),
        ],
    })?;
    let snapshot = read(fixture.root())?;
    let battery =
        snapshot.batteries.first().ok_or("battery missing")?;
    assert_eq!(battery.capacity.unit, Unit::WattHours);
    assert!(
        (battery.capacity.full.ok_or("full missing")? - 48.0).abs()
            < 0.001
    );
    assert!(
        (battery.health.ok_or("health missing")? - 80.0).abs()
            < 0.001
    );
    assert_eq!(battery.remaining, Some(Duration::from_hours(2)));
    Ok(())
}

#[test]
fn health_never_combines_charge_and_energy() -> Outcome {
    let fixture = Fixture::new()?;
    fixture.supply(Supply {
        id: "mixed-pack",
        fields: &[
            ("type", "Battery"),
            ("charge_full", "4000000"),
            ("energy_full_design", "60000000"),
        ],
    })?;
    let snapshot = read(fixture.root())?;
    assert!(
        snapshot
            .batteries
            .first()
            .ok_or("battery missing")?
            .health
            .is_none()
    );
    Ok(())
}

#[test]
fn missing_and_invalid_readings_remain_unavailable() -> Outcome {
    let fixture = Fixture::new()?;
    fixture.supply(Supply {
        id: "minimal-pack",
        fields: &[
            ("type", "Battery"),
            ("capacity", "101"),
            ("voltage_now", "NaN"),
            ("charge_full_design", "0"),
        ],
    })?;
    let snapshot = read(fixture.root())?;
    let battery =
        snapshot.batteries.first().ok_or("battery missing")?;
    assert_eq!(battery.status, Status::Unknown);
    assert!(
        battery.percent.is_none()
            && battery.health.is_none()
            && battery.voltage.is_none()
    );
    assert!(
        battery.remaining.is_none() && battery.manufacturer.is_none()
    );
    Ok(())
}

#[test]
fn multiple_batteries_and_usb_power_are_discovered_by_type() -> Outcome
{
    let fixture = Fixture::new()?;
    for (id, fields) in [
        ("pack-z", vec![("type", "Battery")]),
        ("pack-a", vec![("type", "Battery")]),
        ("empty-slot", vec![("type", "Battery"), ("present", "0")]),
        ("charger", vec![("type", "USB_C"), ("online", "1")]),
        ("barrel", vec![("type", "Mains"), ("online", "0")]),
    ] {
        fixture.supply(Supply {
            id,
            fields: &fields,
        })?;
    }
    let snapshot = read(fixture.root())?;
    assert_eq!(snapshot.external, Some(true));
    assert_eq!(
        snapshot
            .batteries
            .iter()
            .map(|battery| battery.id.as_str())
            .collect::<Vec<_>>(),
        ["pack-a", "pack-z"]
    );
    Ok(())
}

#[test]
fn firmware_time_reading_takes_precedence_over_rate_estimate()
-> Outcome {
    let fixture = Fixture::new()?;
    fixture.supply(Supply {
        id: "pack",
        fields: &[
            ("type", "Battery"),
            ("status", "Discharging"),
            ("time_to_empty_now", "1800"),
            ("charge_now", "2000000"),
            ("current_now", "1000000"),
        ],
    })?;
    let snapshot = read(fixture.root())?;
    assert_eq!(
        snapshot
            .batteries
            .first()
            .ok_or("battery missing")?
            .remaining,
        Some(Duration::from_mins(30))
    );
    Ok(())
}
