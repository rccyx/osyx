use super::state::State;
use crate::{
    filesystem::{Device, Placement},
    health::{self, Report, Status},
    scan::Node,
};
use std::{fmt::Write, path::Path};

struct Labeled<'a> {
    _label: &'static str,
    _value: Option<&'a str>,
}

const UNITS: [&str; 6] = ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];

pub fn bytes(value: u64) -> String {
    let mut divisor = 1_u64;
    let mut unit = "B";
    for next in UNITS {
        let next_divisor = divisor.saturating_mul(1024);
        if value < next_divisor {
            break;
        }
        divisor = next_divisor;
        unit = next;
    }
    if divisor == 1 {
        return format!("{value} B");
    }
    let whole = value.checked_div(divisor).unwrap_or(0);
    let tenth = value
        .checked_rem(divisor)
        .unwrap_or(0)
        .saturating_mul(10)
        .checked_div(divisor)
        .unwrap_or(0);
    format!("{whole}.{tenth} {unit}")
}

pub fn percent(part: u64, total: u64) -> u16 {
    let value = u128::from(part)
        .saturating_mul(100)
        .checked_div(u128::from(total))
        .unwrap_or(0)
        .min(100);
    u16::try_from(value).unwrap_or(100)
}

pub const fn size(node: &Node, apparent: bool) -> u64 {
    if apparent {
        node.apparent
    } else {
        node.allocated
    }
}

pub fn entry(node: &Node, path: &Path) -> String {
    let mut text = format!(
        "{}\n\n",
        tui::escape_control(&path.to_string_lossy())
    );
    if node.boundary {
        text.push_str("Separate mount. Enter to scan it.");
        return text;
    }
    let _written = writeln!(
        text,
        "On disk  {}\nLogical  {}",
        bytes(node.allocated),
        bytes(node.apparent)
    );
    if node.directory {
        let _written = writeln!(text, "Files    {}", node.files);
    } else if node.links > 1 {
        let _written = writeln!(text, "Links    {}", node.links);
    }
    if node.symlink {
        text.push_str("Symbolic link");
    }
    text
}

pub fn drive(state: &State) -> String {
    let Some(observation) = &state.observation else {
        return "Reading filesystem and drive information…".into();
    };
    let mut text = String::new();
    match &observation.filesystem.placement {
        Ok(placement) => _placement(&mut text, placement),
        Err(error) => _error(&mut text, error),
    }
    let Some(device) =
        observation.filesystem.devices().get(state.device)
    else {
        text.push_str("No physical drive backs this filesystem.");
        return text;
    };
    _hardware(&mut text, device);
    match observation.health.get(state.device) {
        Some(Ok(report)) => _report(&mut text, report),
        Some(Err(error)) => {
            text.push_str("\nSMART unavailable\n");
            _error(&mut text, error);
            if !state.elevated {
                text.push_str(
                    "\nh: authorize read-only access with sudo",
                );
            }
        }
        None => text.push_str("\nSMART unavailable"),
    }
    text
}

pub fn summary(state: &State) -> String {
    let Some(observation) = &state.observation else {
        return "Reading drive information…".into();
    };
    let Some(device) =
        observation.filesystem.devices().get(state.device)
    else {
        return drive(state);
    };
    let model =
        device.model.as_deref().unwrap_or("Model unavailable");
    let mut text = format!(
        "{}  {}\n",
        tui::escape_control(&device.path.to_string_lossy()),
        tui::escape_control(model.trim())
    );
    match observation.health.get(state.device) {
        Some(Ok(report)) => _brief(&mut text, report),
        Some(Err(health::Error::Open { .. })) if !state.elevated => {
            text.push_str("SMART needs device access. ");
            text.push_str("Press h to authorize through sudo.");
        }
        Some(Err(error)) => {
            text.push_str("SMART unavailable: ");
            text.push_str(&tui::escape_control(&tui::error_chain(
                error,
            )));
        }
        None => text.push_str("SMART unavailable"),
    }
    text
}

pub const fn status(status: Status) -> &'static str {
    match status {
        Status::Passed => "passed",
        Status::Failed => "FAILED",
        Status::Unknown => "unknown",
    }
}

fn _placement(text: &mut String, placement: &Placement) {
    let mount = &placement.mount;
    let _written = writeln!(
        text,
        "Mount   {}\nSource  {}\nType    {}\n",
        tui::escape_control(&mount.target.to_string_lossy()),
        tui::escape_control(&mount.source),
        tui::escape_control(&mount.fstype)
    );
    if let Err(error) = &placement.devices {
        _error(text, error);
    }
}

fn _error(text: &mut String, error: &dyn std::error::Error) {
    let message = tui::escape_control(&tui::error_chain(error));
    let _written = writeln!(text, "{message}");
}

fn _report(text: &mut String, report: &Report) {
    let _written =
        writeln!(text, "\nSMART  {}", status(report.status));
    for reading in &report.readings {
        let _written =
            writeln!(text, "{}  {}", reading.label, reading.value);
    }
    if let Some(note) = &report.note {
        let _written =
            writeln!(text, "\n{}", tui::escape_control(note));
    }
}

fn _brief(text: &mut String, report: &Report) {
    let partial = if report.note.is_some() {
        " · partial readings (i)"
    } else {
        ""
    };
    let _written =
        writeln!(text, "SMART {}{partial}", status(report.status));
    let readings: Vec<_> = report
        .readings
        .iter()
        .take(6)
        .map(|reading| {
            format!("{}: {}", reading.label, reading.value)
        })
        .collect();
    text.push_str(&readings.join("   "));
}

fn _hardware(text: &mut String, device: &Device) {
    let _written = writeln!(
        text,
        "Device  {}",
        tui::escape_control(&device.path.to_string_lossy())
    );
    let labels = [
        Labeled {
            _label: "Model",
            _value: device.model.as_deref(),
        },
        Labeled {
            _label: "Serial",
            _value: device.serial.as_deref(),
        },
        Labeled {
            _label: "Transport",
            _value: device.tran.as_deref(),
        },
    ];
    for labeled in labels {
        if let Some(value) = labeled._value {
            let value = tui::escape_control(value.trim());
            let _written =
                writeln!(text, "{}  {value}", labeled._label);
        }
    }
    if let Some(size) = device.size {
        let _written = writeln!(text, "Capacity  {}", bytes(size));
    }
    if let Some(rotational) = device.rota {
        let _written = writeln!(text, "Rotational  {rotational}");
    }
}
