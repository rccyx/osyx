use crate::model::{
    Device, Diagnostics, Known, Latency, Link, Network, Outcome,
    Security, Signal, Snapshot, Telemetry,
};
use tui::{error_chain, escape_control};

pub use devices::{headcount, kind, label, maker, notes, peer, tags};

mod devices;

pub fn status(snapshot: &Snapshot, device: &Device) -> String {
    let mut lines = vec![
        format!("Interface: {}", escape_control(&device.name)),
        format!("Power: {}", _on(device.powered)),
        format!("Mode: {}", escape_control(&device.mode)),
        format!("Address: {}", escape_control(&device.address)),
    ];
    let Some(link) = snapshot.link(device) else {
        lines.push("Link state unavailable".into());
        return lines.join("\n");
    };
    let scanning = if link.scanning { " (scanning)" } else { "" };
    lines.push(format!(
        "State: {}{scanning}",
        escape_control(link.state.as_str())
    ));
    let connected = snapshot.connected(device);
    if let Some(network) = connected {
        lines.push(format!(
            "Connected: {}",
            escape_control(&network.name)
        ));
        lines.push(format!(
            "Network type: {}",
            security(&network.security)
        ));
        lines.push(format!(
            "Network signal: {}",
            signal(network.signal)
        ));
    } else if link.connected.is_some() {
        lines.push("Connected network: unavailable".into());
    }
    if let Some(diagnostics) = &link.diagnostics {
        _diagnostics(&mut lines, diagnostics);
    }
    if connected.is_some() {
        _telemetry(&mut lines, link.telemetry);
    }
    _addresses(&mut lines, link);
    if let Some(peers) = &link.peers {
        lines
            .push(format!("LAN neighbors observed: {}", peers.len()));
        lines.extend(peers.iter().map(peer));
    }
    lines.join("\n")
}

pub fn compact(snapshot: &Snapshot, device: &Device) -> String {
    let Some(link) = snapshot.link(device) else {
        return "Link state unavailable".into();
    };
    let Some(network) = snapshot.connected(device) else {
        return escape_control(link.state.as_str());
    };
    let mut lines = vec![format!(
        "Connected: {} · {}",
        escape_control(&network.name),
        signal(network.signal)
    )];
    _telemetry(&mut lines, link.telemetry);
    if let Some(diagnostics) = &link.diagnostics {
        lines.extend(_radio(diagnostics));
    }
    lines.join("\n")
}

pub fn signal_short(value: Option<Signal>) -> String {
    match value {
        Some(Signal::Dbm(value)) => _rounded_dbm(value),
        Some(Signal::Quality(value)) => format!("{value}%"),
        None => "n/a".into(),
    }
}

pub fn network(network: &Network) -> String {
    [
        format!("Selected: {}", escape_control(&network.name)),
        format!("Security: {}", security(&network.security)),
        format!("Signal: {}", signal(network.signal)),
    ]
    .join("\n")
}

pub fn known(known: &Known) -> String {
    let last = known
        .last_connected
        .as_deref()
        .map_or_else(|| "unavailable".to_owned(), escape_control);
    [
        format!("Saved: {}", escape_control(&known.name)),
        format!("Security: {}", security(&known.security)),
        format!("Autoconnect: {}", _on(known.autoconnect)),
        format!(
            "Hidden: {}",
            if known.hidden { "yes" } else { "no" }
        ),
        format!("Last connected: {last}"),
    ]
    .join("\n")
}

pub fn security(kind: &Security) -> String {
    match kind {
        Security::Open => "Open".into(),
        Security::Psk => "WPA personal".into(),
        Security::Enterprise => "Enterprise (802.1X)".into(),
        Security::Wep => "WEP".into(),
        Security::Owe => "Enhanced Open".into(),
        Security::Unknown(other) => {
            format!("Unknown ({})", escape_control(other))
        }
    }
}

pub fn signal(value: Option<Signal>) -> String {
    match value {
        Some(Signal::Dbm(value)) => {
            format!("{} dBm", _rounded_dbm(value))
        }
        Some(Signal::Quality(value)) => format!("{value}%"),
        None => "unavailable".into(),
    }
}

pub fn outcome(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Scanned => "Scan complete".into(),
        Outcome::Connected { name } => {
            format!("Connected to {}", escape_control(name))
        }
        Outcome::Disconnected => "Disconnected".into(),
        Outcome::Power(true) => "Wi-Fi enabled".into(),
        Outcome::Power(false) => "Wi-Fi disabled".into(),
        Outcome::Forgot { name } => {
            format!("Forgot {}", escape_control(name))
        }
        Outcome::Autoconnect(true) => "Autoconnect enabled".into(),
        Outcome::Autoconnect(false) => "Autoconnect disabled".into(),
        Outcome::Qr(code) => {
            format!("QR ready for {}", escape_control(&code.name))
        }
    }
}

const fn _on(enabled: bool) -> &'static str {
    if enabled { "on" } else { "off" }
}

fn _rounded_dbm(value: i16) -> String {
    format!("{:.0}", f64::from(value) / 100.0)
}

fn _telemetry(lines: &mut Vec<String>, metrics: Telemetry) {
    lines.push(metrics.traffic.map_or_else(
        || "Traffic unavailable".into(),
        |traffic| {
            format!(
                "Traffic ↓{:.2} ↑{:.2} MB/s",
                traffic.rx_mb_per_sec, traffic.tx_mb_per_sec
            )
        },
    ));
    lines.push(match (metrics.latency, metrics.gateway) {
        (Some(latency), _) => {
            format!("Gateway · {}", _latency(latency))
        }
        (None, Some(_)) => "Gateway latency unavailable".into(),
        (None, None) => "Gateway unavailable".into(),
    });
}

fn _latency(measured: Latency) -> String {
    let unanswered = measured.sent.saturating_sub(measured.received);
    let loss = f64::from(unanswered) * 100.0
        / f64::from(measured.sent.max(1));
    measured.rtt_ms.map_or_else(
        || format!("No reply · {loss:.0}% loss"),
        |rtt| format!("{rtt:.1} ms · {loss:.0}% loss"),
    )
}

fn _radio(diagnostics: &Diagnostics) -> Option<String> {
    match (diagnostics.frequency, diagnostics.rssi) {
        (Some(frequency), Some(rssi)) => {
            Some(format!("{} · {rssi} dBm", _band(frequency)))
        }
        (Some(frequency), None) => Some(_band(frequency).to_owned()),
        (None, Some(rssi)) => Some(format!("RSSI: {rssi} dBm")),
        (None, None) => None,
    }
}

const fn _band(mhz: u32) -> &'static str {
    match mhz {
        2400..=2499 => "2.4 GHz",
        4900..=4999 => "4.9 GHz",
        5000..=5924 => "5 GHz",
        5925..=7125 => "6 GHz",
        57_000..=71_000 => "60 GHz",
        _ => "Band unavailable",
    }
}

fn _addresses(lines: &mut Vec<String>, link: &Link) {
    if link.addresses.is_empty() {
        lines.push("IP: none observed".into());
    } else {
        lines.push(format!("IP: {}", link.addresses.join(", ")));
    }
    if let Some(gateway) = link.telemetry.gateway {
        lines.push(format!("Default gateway: {gateway}"));
    }
    lines.extend(
        link.warnings
            .iter()
            .map(|warning| escape_control(&error_chain(warning))),
    );
}

// iwd reports the negotiated suite as text like WPA2-Personal
fn _diagnostics(lines: &mut Vec<String>, diagnostics: &Diagnostics) {
    lines.extend(_radio(diagnostics));
    let Diagnostics {
        security,
        average_rssi,
        connected_time,
        ..
    } = diagnostics;
    let rows = [
        ("Security", security.as_deref().map(escape_control)),
        (
            "Average signal",
            average_rssi.map(|rssi| format!("{rssi} dBm")),
        ),
        (
            "Connected for",
            connected_time.map(|time| format!("{time}s")),
        ),
    ];
    for (label, value) in rows {
        if let Some(value) = value {
            lines.push(format!("{label}: {value}"));
        }
    }
}
