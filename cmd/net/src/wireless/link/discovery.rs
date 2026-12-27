use super::{
    command::{self, Invocation, LIMIT},
    error::{Error, MalformedSnafu},
    stats::Gateways,
};
use crate::model::{Advertisement, Identity, Peer};
use std::{
    collections::BTreeMap,
    net::IpAddr,
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(super) struct Discovery {
    _network: String,
    _interface: String,
    _browsed: Option<Instant>,
    _advertised: Option<Browsed>,
}

// a failed browse is kept with the cache entry so the warning stays put
// until the next rebrowse
type Browsed = Result<Vec<Advertisement>, Arc<Error>>;

pub(super) struct DiscoveryQuery<'a> {
    pub interface: &'a str,
    pub network: &'a str,
    pub gateways: Option<Gateways>,
    pub peers: &'a mut [Peer],
    pub advertised: &'a mut Vec<Advertisement>,
}

struct Announced {
    hostname: String,
    address: IpAddr,
    service: String,
    model: Option<String>,
}

#[derive(Default)]
struct Gathered {
    addresses: Vec<IpAddr>,
    identity: Identity,
}

struct Placement<'a> {
    gateways: Option<Gateways>,
    peers: &'a mut [Peer],
    advertised: &'a mut Vec<Advertisement>,
}

const REBROWSE: Duration = Duration::from_secs(15);
const BROWSE: [&str; 7] =
    ["-a", "-r", "-p", "-t", "-l", "-d", "local"];
// TXT keys that carry a model name: cast devices use md, Apple devices
// model, printers ty and product, IPP over USB usb_MDL
const MODEL_KEYS: [&str; 5] =
    ["md", "model", "ty", "product", "usb_MDL"];

impl Discovery {
    pub async fn read(
        &mut self,
        query: DiscoveryQuery<'_>,
    ) -> Result<(), Arc<Error>> {
        let stale = self._stale(&query);
        let DiscoveryQuery {
            interface,
            network,
            gateways,
            peers,
            advertised,
        } = query;
        if stale {
            network.clone_into(&mut self._network);
            interface.clone_into(&mut self._interface);
            self._browsed = Some(Instant::now());
            self._advertised =
                Some(_browse(interface).await.map_err(Arc::new));
        }
        let Some(browsed) = &self._advertised else {
            return Ok(());
        };
        let devices = browsed.as_ref().map_err(Arc::clone)?;
        _place_all(
            devices,
            Placement {
                gateways,
                peers,
                advertised,
            },
        );
        Ok(())
    }

    fn _stale(&self, query: &DiscoveryQuery<'_>) -> bool {
        self._network != query.network
            || self._interface != query.interface
            || self
                ._browsed
                .is_none_or(|last| last.elapsed() >= REBROWSE)
    }
}

fn _place_all(
    devices: &[Advertisement],
    mut placement: Placement<'_>,
) {
    for device in devices {
        let addresses = _outside(device, placement.gateways);
        if !addresses.is_empty() {
            _place(
                &mut placement,
                Advertisement {
                    hostname: device.hostname.clone(),
                    addresses,
                    identity: device.identity.clone(),
                },
            );
        }
    }
}

fn _outside(
    device: &Advertisement,
    gateways: Option<Gateways>,
) -> Vec<IpAddr> {
    device
        .addresses
        .iter()
        .copied()
        .filter(|address| {
            gateways
                .is_none_or(|gateways| !gateways.contains(*address))
        })
        .collect()
}

fn _place(placement: &mut Placement<'_>, device: Advertisement) {
    let owner = placement.peers.iter_mut().find(|peer| {
        peer.neighbors
            .iter()
            .any(|neighbor| device.addresses.contains(&neighbor.ip))
    });
    match owner {
        Some(peer) if !peer.gateway => _adopt(peer, device),
        Some(_) => (),
        None => placement.advertised.push(device),
    }
}

fn _adopt(peer: &mut Peer, device: Advertisement) {
    let Advertisement {
        hostname, identity, ..
    } = device;
    peer.hostname = Some(hostname);
    peer.identity.model =
        peer.identity.model.take().or(identity.model);
    peer.identity.services.extend(identity.services);
}

async fn _browse(
    interface: &str,
) -> Result<Vec<Advertisement>, Error> {
    let run = command::stdout(Invocation {
        program: "avahi-browse",
        args: &BROWSE,
        limit: LIMIT,
    })
    .await;
    let bytes = match run {
        Err(error) if command::uninstalled(&error) => {
            return Ok(Vec::new());
        }
        run => run?,
    };
    let text = command::text(&bytes, "local service announcements")?;
    let mut devices = BTreeMap::<String, Gathered>::new();
    for line in text.lines() {
        if let Some(device) = _advertisement(line, interface)? {
            _gather(&mut devices, device);
        }
    }
    Ok(devices.into_iter().map(_advertised).collect())
}

fn _gather(
    devices: &mut BTreeMap<String, Gathered>,
    device: Announced,
) {
    let gathered = devices.entry(device.hostname).or_default();
    gathered.addresses.push(device.address);
    gathered.identity.services.push(device.service);
    let identity = &mut gathered.identity;
    identity.model = identity.model.take().or(device.model);
}

fn _advertised(entry: (String, Gathered)) -> Advertisement {
    let (hostname, mut gathered) = entry;
    gathered.addresses.sort_unstable();
    gathered.addresses.dedup();
    gathered.identity.services.sort_unstable();
    gathered.identity.services.dedup();
    Advertisement {
        hostname,
        addresses: gathered.addresses,
        identity: gathered.identity,
    }
}

fn _advertisement(
    line: &str,
    interface: &str,
) -> Result<Option<Announced>, Error> {
    let fields: Vec<&str> = line.split(';').collect();
    if fields.first() != Some(&"=")
        || fields.get(1) != Some(&interface)
    {
        return Ok(None);
    }
    let malformed = || {
        MalformedSnafu {
            what: "avahi-browse line",
            line,
        }
        .build()
    };
    let service = fields.get(4).ok_or_else(malformed)?;
    let hostname = fields.get(6).ok_or_else(malformed)?;
    let address = fields
        .get(7)
        .ok_or_else(malformed)?
        .parse()
        .map_err(|_unparsed| malformed())?;
    Ok(Some(Announced {
        hostname: (*hostname).to_owned(),
        address,
        service: (*service).to_owned(),
        model: fields.get(9).and_then(|txt| _model(txt)),
    }))
}

// avahi prints TXT records as space separated quoted key=value pairs
fn _model(txt: &str) -> Option<String> {
    let pairs: Vec<(&str, &str)> = txt
        .split("\" \"")
        .filter_map(|item| item.trim_matches('"').split_once('='))
        .collect();
    MODEL_KEYS.iter().find_map(|wanted| {
        pairs
            .iter()
            .find(|(key, value)| key == wanted && !value.is_empty())
            .map(|(_, value)| (*value).to_owned())
    })
}

#[cfg(test)]
#[path = "../../../tests/unit/discovery.rs"]
mod tests;
