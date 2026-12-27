use crate::model::{Device, Link, Observed, Peer, Reading, Snapshot};
use error::AddressesSnafu;
use inventory::{Inventory, Target};
use nix::ifaddrs::getifaddrs;
use snafu::ResultExt;
use station::{Station, StationQuery};
use std::{collections::HashMap, path::PathBuf};

pub use error::Error;

mod command;
mod discovery;
mod error;
mod inventory;
mod latency;
mod peers;
mod station;
mod stats;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum View {
    Off,
    Networks(Option<String>),
    Devices(Option<String>),
    Status(Option<String>),
}

pub(super) struct Observer {
    _stations: HashMap<String, Station>,
    _names: peers::Names,
    _discovery: discovery::Discovery,
    _inventory: Inventory,
}

pub(super) struct SnapshotView<'a> {
    pub snapshot: &'a mut Snapshot,
    pub view: &'a View,
}

enum Scope {
    All,
    One(String),
}

struct Queries<'a> {
    link: &'a mut Link,
    device: &'a Device,
    view: &'a View,
}

struct PeerQuery<'a> {
    link: &'a mut Link,
    interface: &'a str,
    gateways: Option<stats::Gateways>,
    discover: bool,
}

struct Announce<'a> {
    link: &'a mut Link,
    peers: &'a mut [Peer],
    target: Target<'a>,
    gateways: Option<stats::Gateways>,
}

impl View {
    const fn _radio(&self) -> bool {
        matches!(self, Self::Networks(_) | Self::Status(_))
    }

    const fn _peers(&self) -> bool {
        matches!(self, Self::Devices(_) | Self::Status(_))
    }
}

impl Observer {
    // the maker list path overrides the search of distro package paths
    pub fn new(registry: Option<PathBuf>) -> Self {
        Self {
            _stations: HashMap::new(),
            _names: peers::Names::default(),
            _discovery: discovery::Discovery::default(),
            _inventory: Inventory::new(registry),
        }
    }

    pub async fn read(&mut self, input: SnapshotView<'_>) {
        let SnapshotView { snapshot, view } = input;
        let Some(scope) = _scope(snapshot, view) else {
            self._stations.clear();
            return;
        };
        if !view._radio() {
            self._stations.clear();
        }
        let watched: Vec<String> = snapshot
            .devices
            .iter()
            .filter(|device| {
                scope._includes(device)
                    && snapshot.connected(device).is_some()
            })
            .map(|device| device.path.clone())
            .collect();
        self._stations.retain(|path, _| watched.contains(path));
        let included: HashMap<&str, &Device> = snapshot
            .devices
            .iter()
            .filter(|device| scope._includes(device))
            .map(|device| (device.path.as_str(), device))
            .collect();
        let pairs = snapshot.links.iter_mut().filter_map(|link| {
            Some((*included.get(link.device.as_str())?, link))
        });
        for (device, link) in pairs {
            self._link(Queries { link, device, view }).await;
        }
    }

    async fn _link(&mut self, query: Queries<'_>) {
        let Queries { link, device, view } = query;
        let interface = device.name.as_str();
        if let Some(addresses) = link.note(Observed {
            reading: Reading::Addresses,
            result: _addresses(interface),
        }) {
            link.addresses = addresses;
        }
        if !link.state.is_connected() || link.connected.is_none() {
            return;
        }
        let gateways = link.note(Observed {
            reading: Reading::Route,
            result: stats::gateways(interface).await,
        });
        link.telemetry.gateway =
            gateways.and_then(stats::Gateways::primary);
        if view._radio() {
            let quick = !matches!(view, View::Status(_));
            self._station(link)
                .observe(StationQuery {
                    link,
                    interface,
                    quick,
                })
                .await;
        }
        if view._peers() {
            let discover = matches!(view, View::Devices(_));
            self._peers(PeerQuery {
                link,
                interface,
                gateways,
                discover,
            })
            .await;
        }
    }

    fn _station(&mut self, link: &Link) -> &mut Station {
        let station =
            self._stations.entry(link.device.clone()).or_default();
        station.follow(link.connected.as_ref());
        station
    }

    async fn _peers(&mut self, query: PeerQuery<'_>) {
        let PeerQuery {
            link,
            interface,
            gateways,
            discover,
        } = query;
        let network = link.connected.clone().unwrap_or_default();
        let target = Target {
            interface,
            network: &network,
        };
        // the sweep fills the neighbor table, so it runs before the read
        if discover {
            self._inventory.survey(target).await;
        }
        let Some(mut peers) = link.note(Observed {
            reading: Reading::Neighbors,
            result: peers::read(interface).await,
        }) else {
            return;
        };
        peers::mark_gateways(&mut peers, gateways);
        let named = self
            ._names
            .enrich(peers::NamesQuery {
                network: &network,
                peers: &mut peers,
            })
            .await;
        link.note(Observed {
            reading: Reading::Hostnames,
            result: named,
        });
        if discover {
            self._announce(Announce {
                link: &mut *link,
                peers: &mut peers,
                target,
                gateways,
            })
            .await;
        }
        link.peers = Some(peers);
        if discover {
            self._inventory.identify(link).await;
        }
    }

    async fn _announce(&mut self, announce: Announce<'_>) {
        let Announce {
            link,
            peers,
            target,
            gateways,
        } = announce;
        let discovered = self
            ._discovery
            .read(discovery::DiscoveryQuery {
                interface: target.interface,
                network: target.network,
                gateways,
                peers,
                advertised: &mut link.advertised,
            })
            .await;
        link.note(Observed {
            reading: Reading::Discovery,
            result: discovered,
        });
    }
}

impl Scope {
    fn _includes(&self, device: &Device) -> bool {
        match self {
            Self::All => true,
            Self::One(name) => *name == device.name,
        }
    }
}

fn _scope(snapshot: &Snapshot, view: &View) -> Option<Scope> {
    let name = match view {
        View::Off => return None,
        View::Status(None) => return Some(Scope::All),
        View::Networks(name)
        | View::Devices(name)
        | View::Status(name) => name,
    };
    let selected = name.clone().or_else(|| {
        snapshot
            .devices
            .iter()
            .find(|device| snapshot.connected(device).is_some())
            .or_else(|| snapshot.devices.first())
            .map(|device| device.name.clone())
    });
    Some(selected.map_or(Scope::All, Scope::One))
}

fn _addresses(interface: &str) -> Result<Vec<String>, Error> {
    let mut addresses: Vec<String> = getifaddrs()
        .context(AddressesSnafu)?
        .filter(|entry| entry.interface_name == interface)
        .filter_map(|entry| {
            let address = entry.address?;
            address
                .as_sockaddr_in()
                .map(|ip| ip.ip().to_string())
                .or_else(|| {
                    address
                        .as_sockaddr_in6()
                        .map(|ip| ip.ip().to_string())
                })
        })
        .collect();
    addresses.sort();
    addresses.dedup();
    Ok(addresses)
}
