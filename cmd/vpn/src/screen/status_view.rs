use crate::tunnel::Status;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn describe_status(status: &Status) -> String {
    let Some(profile) = &status.profile else {
        return "Interface: down".into();
    };
    let mut lines = vec![format!(
        "Interface: up (wg-vault)\nActive profile: {profile}"
    )];
    if status.peers.is_empty() {
        lines.push("No configured peers".into());
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    for (index, peer) in status.peers.iter().enumerate() {
        let handshake = if peer.handshake == 0 {
            "never".into()
        } else if peer.handshake > now {
            "timestamp is ahead of local clock".into()
        } else {
            format!("{}s ago", now.saturating_sub(peer.handshake))
        };
        lines.push(format!("\nPeer {}: {}\nHandshake: {handshake}\nReceived: {}   Sent: {}",
            index.saturating_add(1), peer.endpoint, _bytes(peer.received), _bytes(peer.sent)));
    }
    lines.join("\n")
}

#[expect(
    clippy::arithmetic_side_effects,
    reason = "units are nonzero powers of two and the fractional digit is bounded"
)]
fn _bytes(bytes: u64) -> String {
    for (unit, label) in [
        (1_u64 << 40, "TiB"),
        (1 << 30, "GiB"),
        (1 << 20, "MiB"),
        (1 << 10, "KiB"),
    ] {
        if bytes >= unit {
            return format!(
                "{}.{} {label}",
                bytes / unit,
                (bytes % unit) * 10 / unit
            );
        }
    }
    format!("{bytes} B")
}
