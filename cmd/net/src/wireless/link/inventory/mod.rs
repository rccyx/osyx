use crate::model::{
    Census, Identity, Isolation, Kind, Link, Maker, Observed, Peer,
    Reading,
};
use error::TaskSnafu;
use snafu::ResultExt;
use ssdp::Description;
use std::{
    collections::HashMap,
    convert::identity,
    net::{IpAddr, Ipv4Addr},
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::task::spawn_blocking;
use vendor::Registry;

pub use error::Error;

mod error;
mod kind;
mod roster;
mod ssdp;
mod sweep;
mod vendor;

// who's on the network: a subnet sweep fills the neighbor table, then
// every neighbor gets a maker, a model and a kind, and new ones are
// flagged against the network's history
pub(super) struct Inventory {
    _choice: Option<PathBuf>,
    _registry: Option<Loaded>,
    _survey: Option<Survey>,
    _roster: roster::Roster,
}

#[derive(Clone, Copy)]
pub(super) struct Target<'a> {
    pub interface: &'a str,
    pub network: &'a str,
}

// the list loads once, a missing one stays missing until restart
type Loaded = Result<Option<Arc<Registry>>, Arc<Error>>;

// failures are kept with the survey so their warnings stay put until
// the next one
struct Survey {
    interface: String,
    network: String,
    at: Instant,
    probed: Result<Option<u32>, Arc<Error>>,
    described: HashMap<Ipv4Addr, Description>,
    failure: Option<Arc<Error>>,
}

#[derive(Clone, Copy)]
struct Lookup<'a> {
    registry: Option<&'a Registry>,
    described: Option<&'a HashMap<Ipv4Addr, Description>>,
}

const RESURVEY: Duration = Duration::from_mins(1);
// below this many probed hosts an empty answer says nothing about
// whether the network hides its clients
const CROWD: u32 = 16;
// a gateway answering for this many addresses is proxying ARP
const PROXIED: usize = 3;

impl Inventory {
    pub fn new(choice: Option<PathBuf>) -> Self {
        Self {
            _choice: choice,
            _registry: None,
            _survey: None,
            _roster: roster::Roster::default(),
        }
    }

    pub async fn survey(&mut self, target: Target<'_>) {
        let current = self._survey.as_ref().is_some_and(|survey| {
            survey.interface == target.interface
                && survey.network == target.network
                && survey.at.elapsed() < RESURVEY
        });
        if !current {
            self._survey = Some(_survey(target).await);
        }
    }

    pub async fn identify(&mut self, link: &mut Link) {
        let loaded = self._load().await;
        let registry = link
            .note(Observed {
                reading: Reading::Vendors,
                result: loaded,
            })
            .flatten();
        let probed = self._notes(link);
        let Some(mut peers) = link.peers.take() else {
            return;
        };
        let lookup = Lookup {
            registry: registry.as_deref(),
            described: self
                ._survey
                .as_ref()
                .map(|survey| &survey.described),
        };
        for peer in &mut peers {
            _identify(peer, lookup);
        }
        for device in &mut link.advertised {
            device.identity.kind =
                _kind(Some(&device.hostname), &device.identity);
        }
        let roster = self._roster.mark(&mut peers);
        link.note(Observed {
            reading: Reading::Roster,
            result: roster,
        });
        peers.sort_by_key(|peer| {
            (!peer.new, !peer.gateway, peer.ipv4())
        });
        link.census = Some(Census {
            isolation: _isolation(&peers, probed),
            registry: registry.is_some(),
        });
        link.peers = Some(peers);
    }

    async fn _load(&mut self) -> Loaded {
        if let Some(loaded) = &self._registry {
            return loaded.clone();
        }
        let choice = self._choice.clone();
        let loaded =
            spawn_blocking(move || vendor::load(choice.as_deref()))
                .await
                .context(TaskSnafu)
                .and_then(identity)
                .map(|registry| registry.map(Arc::new))
                .map_err(Arc::new);
        self._registry.insert(loaded).clone()
    }

    fn _notes(&self, link: &mut Link) -> Option<u32> {
        let survey = self._survey.as_ref()?;
        if let Some(failure) = &survey.failure {
            link.note(Observed {
                reading: Reading::Models,
                result: Err::<(), _>(Arc::clone(failure)),
            });
        }
        link.note(Observed {
            reading: Reading::Sweep,
            result: survey.probed.clone(),
        })
        .flatten()
    }
}

async fn _survey(target: Target<'_>) -> Survey {
    let mut survey = Survey {
        interface: target.interface.to_owned(),
        network: target.network.to_owned(),
        at: Instant::now(),
        probed: Ok(None),
        described: HashMap::new(),
        failure: None,
    };
    let subnet = match sweep::subnet(target.interface) {
        Ok(Some(subnet)) => subnet,
        Ok(None) => return survey,
        Err(error) => {
            survey.probed = Err(Arc::new(error));
            return survey;
        }
    };
    let (swept, seen) = tokio::join!(
        sweep::sweep(subnet),
        ssdp::discover(subnet.own)
    );
    survey.probed = swept.map(Some).map_err(Arc::new);
    match seen {
        Ok(sighting) => {
            survey.described = sighting.described;
            survey.failure = sighting.failure.map(Arc::new);
        }
        Err(error) => survey.failure = Some(Arc::new(error)),
    }
    survey
}

fn _identify(peer: &mut Peer, lookup: Lookup<'_>) {
    peer.identity.private = vendor::private(&peer.mac);
    peer.identity.maker = if peer.identity.private {
        Maker::Unlisted
    } else {
        lookup.registry.map_or(Maker::Unknown, |registry| {
            registry.maker(&peer.mac)
        })
    };
    if let Some(description) = _description(peer, lookup.described) {
        _describe(peer, description);
    }
    peer.identity.kind = if peer.gateway {
        Kind::Router
    } else {
        _kind(peer.hostname.as_deref(), &peer.identity)
    };
}

fn _description<'a>(
    peer: &Peer,
    described: Option<&'a HashMap<Ipv4Addr, Description>>,
) -> Option<&'a Description> {
    let described = described?;
    peer.neighbors
        .iter()
        .find_map(|neighbor| match neighbor.ip {
            IpAddr::V4(ip) => described.get(&ip),
            IpAddr::V6(_) => None,
        })
}

// the device's own description beats a guess from its address
fn _describe(peer: &mut Peer, description: &Description) {
    let identity = &mut peer.identity;
    identity.model =
        identity.model.take().or_else(|| description.model.clone());
    let named = matches!(identity.maker, Maker::Named(_));
    if let Some(maker) = description.maker.as_ref().filter(|_| !named)
    {
        identity.maker = Maker::Named(maker.clone());
    }
    identity.services.extend(description.device_type.clone());
    peer.hostname =
        peer.hostname.take().or_else(|| description.name.clone());
}

fn _kind(hostname: Option<&str>, identity: &Identity) -> Kind {
    let maker = match &identity.maker {
        Maker::Named(name) => Some(name.as_str()),
        Maker::Unlisted | Maker::Unknown => None,
    };
    let hints = hostname
        .into_iter()
        .chain(maker)
        .chain(identity.model.as_deref())
        .chain(identity.services.iter().map(String::as_str));
    kind::guess(hints)
}

fn _isolation(
    peers: &[Peer],
    probed: Option<u32>,
) -> Option<Isolation> {
    let gateway = peers.iter().find(|peer| peer.gateway)?;
    let answered = gateway
        .neighbors
        .iter()
        .filter(|neighbor| neighbor.ip.is_ipv4())
        .count();
    if answered >= PROXIED {
        return Some(Isolation::Proxied);
    }
    let alone = peers.iter().all(|peer| peer.gateway);
    let crowded = probed.is_some_and(|probed| probed >= CROWD);
    (alone && crowded).then_some(Isolation::Silent)
}

#[cfg(test)]
#[path = "../../../../tests/unit/inventory.rs"]
mod tests;
