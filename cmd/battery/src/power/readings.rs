use std::{fs, path::Path};

pub(super) fn text(path: &Path, field: &str) -> Option<String> {
    let text = fs::read_to_string(path.join(field)).ok()?;
    let text: String =
        text.trim().chars().filter(|ch| !ch.is_control()).collect();
    (!text.is_empty()).then_some(text)
}

pub(super) fn number(path: &Path, field: &str) -> Option<f64> {
    text(path, field)?
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
}

pub(super) fn positive(path: &Path, field: &str) -> Option<f64> {
    number(path, field).filter(|value| *value >= 0.0)
}

pub(super) fn micro(path: &Path, field: &str) -> Option<f64> {
    positive(path, field).map(|value| value / 1_000_000.0)
}

pub(super) fn current(path: &Path) -> Option<f64> {
    number(path, "current_now").map(|value| value.abs() / 1_000_000.0)
}

pub(super) fn power(path: &Path) -> Option<f64> {
    micro(path, "power_now").or_else(|| {
        Some(micro(path, "voltage_now")? * current(path)?)
    })
}
