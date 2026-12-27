use super::{
    Error,
    error::{
        CrampedSnafu, DisconnectedSnafu, NoInterfaceSnafu,
        NotTerminalSnafu, SizeSnafu, TtySnafu, WriteSnafu,
    },
};
use crate::{
    model::{
        Advertisement, Device, Link, Peer, Snapshot, signal_bars,
    },
    qr::Code,
    readout,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    fs::OpenOptions,
    io::{self, BufRead, BufReader, IsTerminal, Write},
    net::Ipv4Addr,
};
use tui::{error_chain, escape_control};

const QR_MARGIN: u16 = 2;
const DEVICES: &str = concat!(
    "  IP               MAC                NAME",
    "                      MAKER                  TYPE",
);

pub(super) fn status(
    snapshot: &Snapshot,
    name: Option<&str>,
) -> Result<(), Error> {
    let devices = match name {
        Some(name) => vec![snapshot.device(Some(name))?],
        None => snapshot.devices.iter().collect(),
    };
    ensure!(!devices.is_empty(), NoInterfaceSnafu);
    let reports: Vec<String> = devices
        .into_iter()
        .map(|device| readout::status(snapshot, device))
        .collect();
    writeln!(io::stdout(), "{}", reports.join("\n\n"))
        .context(WriteSnafu)
}

pub(super) fn networks(
    snapshot: &Snapshot,
    device: &Device,
) -> Result<(), Error> {
    let mut lines = vec!["SIGNAL          SECURITY  SSID".to_owned()];
    lines.extend(
        snapshot
            .networks
            .iter()
            .filter(|network| network.device == device.path)
            .map(|network| {
                format!(
                    "{} {:4} {:>8}  {:<8}  {}{}",
                    if network.connected { "●" } else { " " },
                    signal_bars(network.signal),
                    readout::signal(network.signal),
                    escape_control(network.security.as_str()),
                    escape_control(&network.name),
                    if network.known.is_some() {
                        " [saved]"
                    } else {
                        ""
                    },
                )
            }),
    );
    if lines.len() == 1 {
        lines.push("No networks discovered".into());
    }
    writeln!(io::stdout(), "{}", lines.join("\n"))
        .context(WriteSnafu)?;
    snapshot.link(device).map_or(Ok(()), _warnings)
}

// new devices come first with a dot, the gateway and this machine are
// labeled so the rest reads as everyone else
pub(super) fn devices(
    snapshot: &Snapshot,
    device: &Device,
) -> Result<(), Error> {
    snapshot.connected(device).context(DisconnectedSnafu)?;
    let link = snapshot.link(device).context(DisconnectedSnafu)?;
    if let Some(peers) = &link.peers {
        let mut lines = vec![
            readout::headcount(link).unwrap_or_default(),
            DEVICES.to_owned(),
        ];
        lines.extend(_you(link, device));
        lines.extend(peers.iter().map(_peer));
        lines.extend(link.advertised.iter().map(_advertised));
        lines.extend(
            readout::notes(link)
                .into_iter()
                .map(|note| format!("\n{note}")),
        );
        writeln!(io::stdout(), "{}", lines.join("\n"))
            .context(WriteSnafu)?;
    }
    _warnings(link)
}

pub(super) fn known(snapshot: &Snapshot) -> Result<(), Error> {
    let mut lines: Vec<String> = snapshot
        .known
        .iter()
        .map(|known| {
            format!(
                "{:<8} {:<4}  {}{}",
                escape_control(known.security.as_str()),
                if known.autoconnect { "auto" } else { "off" },
                escape_control(&known.name),
                if known.hidden { " [hidden]" } else { "" },
            )
        })
        .collect();
    if lines.is_empty() {
        lines.push("No saved networks".into());
    }
    writeln!(io::stdout(), "{}", lines.join("\n")).context(WriteSnafu)
}

pub(super) fn qr(code: &Code) -> Result<(), Error> {
    ensure!(io::stdout().is_terminal(), NotTerminalSnafu);
    let (width, height) =
        ratatui::crossterm::terminal::size().context(SizeSnafu)?;
    ensure!(
        width >= code.width
            && height >= code.height.saturating_add(QR_MARGIN),
        CrampedSnafu
    );
    let mut out = io::stdout().lock();
    writeln!(out, "SSID: {}", escape_control(&code.name))
        .context(WriteSnafu)?;
    for row in code.image.lines() {
        writeln!(out, "\x1b[30;47m{row}\x1b[0m")
            .context(WriteSnafu)?;
    }
    Ok(())
}

pub(super) fn confirm(title: &str) -> Result<bool, Error> {
    let mut tty = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty")
        .context(TtySnafu)?;
    write!(tty, "{title}\nConfirm [y/N]: ").context(TtySnafu)?;
    tty.flush().context(TtySnafu)?;
    let mut answer = String::new();
    BufReader::new(tty)
        .read_line(&mut answer)
        .context(TtySnafu)?;
    Ok(matches!(answer.trim(), "y" | "Y"))
}

fn _warnings(link: &Link) -> Result<(), Error> {
    for warning in &link.warnings {
        let message = escape_control(&error_chain(warning));
        writeln!(io::stderr(), "net: {message}")
            .context(WriteSnafu)?;
    }
    Ok(())
}

fn _you(link: &Link, device: &Device) -> Option<String> {
    let address = link
        .addresses
        .iter()
        .find(|address| address.parse::<Ipv4Addr>().is_ok())?;
    Some(format!(
        "  {address:<16} {:<18} {:<25} {:<22} you",
        escape_control(&device.address),
        "this machine",
        "",
    ))
}

fn _peer(peer: &Peer) -> String {
    let marker = if peer.new { "●" } else { " " };
    let address =
        peer.ipv4().map(|ip| ip.to_string()).unwrap_or_default();
    let name = peer
        .hostname
        .as_deref()
        .or(peer.identity.model.as_deref())
        .map_or_else(|| "-".to_owned(), escape_control);
    format!(
        "{marker} {address:<16} {:<18} {name:<25} {:<22} {}",
        escape_control(&peer.mac),
        readout::maker(&peer.identity),
        readout::tags(peer),
    )
}

fn _advertised(device: &Advertisement) -> String {
    let address = device
        .addresses
        .first()
        .map(ToString::to_string)
        .unwrap_or_default();
    format!(
        "  {address:<16} {:<18} {:<25} {:<22} {}",
        "mDNS only",
        escape_control(&device.hostname),
        "",
        readout::kind(device.identity.kind),
    )
}
