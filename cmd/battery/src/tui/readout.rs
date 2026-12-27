use crate::power::{Battery, Status, Unit};
use ratatui::{
    style::{Color, Style},
    widgets::{Cell, Row},
};

pub(super) fn rows(battery: &Battery) -> Vec<Row<'static>> {
    let unit = match battery.capacity.unit {
        Unit::MilliampHours => "mAh",
        Unit::WattHours => "Wh",
    };
    [
        (
            "Manufacturer",
            battery.manufacturer.clone().unwrap_or_else(_unavailable),
            "Model",
            battery.model.clone().unwrap_or_else(_unavailable),
        ),
        (
            "Health",
            value(battery.health, "%"),
            "Cycles",
            battery.cycles.clone().unwrap_or_else(_unavailable),
        ),
        (
            "Stored",
            value(battery.capacity.now, unit),
            "Full capacity",
            value(battery.capacity.full, unit),
        ),
        (
            "Design capacity",
            value(battery.capacity.design, unit),
            "Voltage",
            value(battery.voltage, "V"),
        ),
        (
            "Current",
            value(battery.current.map(|value| value * 1_000.0), "mA"),
            "Battery power",
            value(battery.power, "W"),
        ),
        (
            "Temperature",
            value(battery.temperature, "°C"),
            "Estimate",
            _remaining(battery),
        ),
    ]
    .into_iter()
    .map(|(left, value, right, other)| {
        Row::new([
            Cell::from(left)
                .style(Style::default().fg(Color::DarkGray)),
            Cell::from(value),
            Cell::from(right)
                .style(Style::default().fg(Color::DarkGray)),
            Cell::from(other),
        ])
    })
    .collect()
}

pub(super) fn value(reading: Option<f64>, unit: &str) -> String {
    reading.map_or_else(_unavailable, |value| {
        format!("{value:.1} {unit}")
    })
}

fn _remaining(battery: &Battery) -> String {
    let Some(duration) = battery.remaining else {
        return _unavailable();
    };
    let minutes = duration.as_secs().saturating_add(30) / 60;
    let destination = if battery.status == Status::Charging {
        "to full"
    } else {
        "left"
    };
    format!("~{}h {:02}m {destination}", minutes / 60, minutes % 60)
}

fn _unavailable() -> String {
    "Unavailable".into()
}
