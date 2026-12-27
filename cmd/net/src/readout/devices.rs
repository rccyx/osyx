use crate::model::{Identity, Isolation, Kind, Link, Maker, Peer};
use tui::escape_control;

const PROXIED: &str = concat!(
    "The access point answers for every address itself, ",
    "so this network hides devices from each other",
);
const SILENT: &str = concat!(
    "Only the gateway answered the sweep, so this network is empty ",
    "or hides devices from each other",
);
const NO_REGISTRY: &str = concat!(
    "Maker names need the IEEE list: install ieee-data on Debian ",
    "or Ubuntu, hwdata on Arch, Fedora or openSUSE, or pass --oui PATH",
);

pub fn peer(device: &Peer) -> String {
    let identity = &device.identity;
    let mut lines: Vec<String> = device
        .hostname
        .iter()
        .map(|name| escape_control(name))
        .collect();
    let model = identity.model.as_deref().map(escape_control);
    let described: Vec<String> = model
        .into_iter()
        .chain(Some(kind(identity.kind).to_owned()))
        .filter(|part| !part.is_empty())
        .collect();
    if !described.is_empty() {
        lines.push(described.join(" · "));
    }
    lines.push(format!("Maker: {}", maker(identity)));
    let gateway = if device.gateway { " · Gateway" } else { "" };
    lines.push(format!("{}{gateway}", escape_control(&device.mac)));
    if device.new {
        lines.push("New on this network".into());
    }
    for neighbor in &device.neighbors {
        let confirmed = neighbor
            .confirmed_secs
            .map(|seconds| format!(" · confirmed {seconds}s ago"))
            .unwrap_or_default();
        lines.push(format!(
            "{}  {}{confirmed}",
            neighbor.ip,
            escape_control(&neighbor.state.join(", "))
        ));
    }
    lines.join("\n")
}

// the most telling name a device has, its maker when nothing else
pub fn label(device: &Peer) -> String {
    let identity = &device.identity;
    device
        .hostname
        .as_deref()
        .or(identity.model.as_deref())
        .map_or_else(|| maker(identity), escape_control)
}

pub fn tags(device: &Peer) -> String {
    [
        kind(device.identity.kind),
        if device.gateway { "gateway" } else { "" },
        if device.identity.private {
            "private"
        } else {
            ""
        },
    ]
    .into_iter()
    .filter(|tag| !tag.is_empty())
    .collect::<Vec<_>>()
    .join(" · ")
}

pub fn maker(identity: &Identity) -> String {
    match &identity.maker {
        Maker::Named(name) => escape_control(name),
        _ if identity.private => "private address".into(),
        Maker::Unlisted => "unlisted".into(),
        Maker::Unknown => "unknown".into(),
    }
}

pub const fn kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Phone => "phone",
        Kind::Tablet => "tablet",
        Kind::Computer => "computer",
        Kind::Tv => "TV",
        Kind::Speaker => "speaker",
        Kind::Printer => "printer",
        Kind::Router => "router",
        Kind::Unknown => "",
    }
}

pub fn headcount(link: &Link) -> Option<String> {
    let peers = link.peers.as_ref()?;
    let total = peers.len().saturating_add(link.advertised.len());
    let fresh = peers.iter().filter(|peer| peer.new).count();
    let noun = if total == 1 { "device" } else { "devices" };
    if fresh == 0 {
        return Some(format!("{total} {noun}"));
    }
    Some(format!("{total} {noun} · {fresh} new"))
}

pub fn notes(link: &Link) -> Vec<String> {
    let Some(census) = link.census else {
        return Vec::new();
    };
    let isolation =
        census.isolation.map(|isolation| match isolation {
            Isolation::Proxied => PROXIED,
            Isolation::Silent => SILENT,
        });
    let registry = (!census.registry).then_some(NO_REGISTRY);
    isolation
        .into_iter()
        .chain(registry)
        .map(str::to_owned)
        .collect()
}
