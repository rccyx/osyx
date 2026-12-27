use super::{
    AP, Error, devices, profile, properties,
    radio::{self, Radio},
    root,
};
use crate::{
    model::{Diagnostics, Known, Network, Signal, Snapshot},
    wireless::bus::{self, Bus, Object, Properties},
};

struct AccessPoint {
    network: Network,
    diagnostics: Diagnostics,
}

struct ScanView<'a> {
    bus: &'a Bus,
    known: &'a [Known],
}

#[derive(Clone, Copy)]
struct Saved<'a> {
    known: &'a [Known],
    available: &'a [String],
    active: Option<&'a str>,
}

#[derive(Clone, Copy)]
struct Seen<'a> {
    path: &'a str,
    properties: &'a Properties,
}

struct Current<'a> {
    radio: &'a Radio<'a>,
    saved: Saved<'a>,
    active_ap: Option<&'a str>,
    connected: bool,
}

pub(super) async fn read(bus: &Bus) -> Result<Snapshot, Error> {
    let powered: bool =
        bus::get(&root(bus).await?, "WirelessEnabled").await?;
    let mut snapshot = Snapshot {
        known: profile::list(bus).await?,
        ..Snapshot::default()
    };
    for path in devices(bus).await? {
        let radio = radio::radio(bus, path.as_str()).await?;
        let device = radio.device(powered)?;
        let mut link = radio.link()?;
        let scan = ScanView {
            bus,
            known: &snapshot.known,
        };
        let points = _networks(&radio, scan).await?;
        let current = link.connected.as_deref();
        link.diagnostics = points
            .iter()
            .find(|point| {
                current == Some(point.network.path.as_str())
            })
            .map(|point| point.diagnostics.clone());
        snapshot
            .networks
            .extend(points.into_iter().map(|point| point.network));
        snapshot.devices.push(device);
        snapshot.links.push(link);
    }
    Ok(snapshot)
}

async fn _networks(
    radio: &Radio<'_>,
    scan: ScanView<'_>,
) -> Result<Vec<AccessPoint>, Error> {
    let ScanView { bus, known } = scan;
    let mut paths = radio.access_points()?;
    let available = radio.available()?;
    let active_ap = radio.active_ap()?;
    let active = radio.profile_path(bus).await?;
    if let Some(current) = &active_ap
        && !paths.contains(current)
    {
        paths.push(current.clone());
    }
    let current = Current {
        radio,
        saved: Saved {
            known,
            available: &available,
            active: active.as_deref(),
        },
        active_ap: active_ap.as_deref(),
        connected: radio.connected()?,
    };
    let mut networks = Vec::new();
    for path in &paths {
        let properties = properties(
            bus,
            Object {
                path,
                interface: AP,
            },
        )
        .await?;
        let seen = Seen {
            path,
            properties: &properties,
        };
        if let Some(point) = _observe(&current, seen)? {
            _insert(&mut networks, point);
        }
    }
    Ok(networks)
}

fn _observe(
    current: &Current<'_>,
    seen: Seen<'_>,
) -> Result<Option<AccessPoint>, Error> {
    let Seen { path, properties } = seen;
    let mut point = _access_point(path, properties)?;
    if point.network.name.is_empty() {
        return Ok(None);
    }
    let network = &mut point.network;
    current.radio.path().clone_into(&mut network.device);
    network.connected =
        current.connected && current.active_ap == Some(path);
    network.known = _saved(network, current.saved);
    Ok(Some(point))
}

fn _saved(network: &Network, saved: Saved<'_>) -> Option<String> {
    if network.connected {
        return saved
            .active
            .filter(|path| {
                saved.known.iter().any(|known| known.path == *path)
            })
            .map(str::to_owned);
    }
    let mut matching = saved.known.iter().filter(|known| {
        known.name == network.name
            && known.security == network.security
            && saved.available.contains(&known.path)
    });
    let first = matching.next()?;
    matching.next().is_none().then(|| first.path.clone())
}

fn _access_point(
    path: &str,
    properties: &Properties,
) -> Result<AccessPoint, Error> {
    let ssid: Vec<u8> = bus::required(properties, "Ssid")?;
    let security = radio::security(properties)?;
    let strength: u8 = bus::required(properties, "Strength")?;
    Ok(AccessPoint {
        diagnostics: Diagnostics {
            bssid: bus::optional(properties, "HwAddress")?,
            frequency: bus::integer(properties, "Frequency")?,
            security: None,
            ..Diagnostics::default()
        },
        network: Network {
            path: path.to_owned(),
            device: String::new(),
            name: profile::ssid_name(&ssid),
            security,
            signal: Some(Signal::Quality(strength)),
            connected: false,
            known: None,
        },
    })
}

fn _insert(networks: &mut Vec<AccessPoint>, next: AccessPoint) {
    let existing = networks.iter_mut().find(|point| {
        point.network.name == next.network.name
            && point.network.security == next.network.security
    });
    let Some(current) = existing else {
        networks.push(next);
        return;
    };
    let stronger = !current.network.connected
        && next.network.signal > current.network.signal;
    if next.network.connected || stronger {
        *current = next;
    }
}
