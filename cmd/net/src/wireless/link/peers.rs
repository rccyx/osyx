use super::{
    command::{self, Invocation, LIMIT},
    error::{DecodeSnafu, Error, LookupSnafu, MalformedSnafu},
    stats::Gateways,
};
use crate::model::{Neighbor, Peer};
use snafu::ResultExt;
use std::{
    collections::{BTreeMap, HashMap},
    net::IpAddr,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::task::JoinSet;

#[derive(Default)]
pub(super) struct Names {
    _network: Option<String>,
    _hosts: HashMap<Address, Host>,
}

pub(super) struct NamesQuery<'a> {
    pub network: &'a str,
    pub peers: &'a mut [Peer],
}

#[derive(serde::Deserialize)]
struct CacheEntry {
    #[serde(rename = "lladdr")]
    mac: Option<String>,
    #[serde(flatten)]
    neighbor: Neighbor,
}

#[derive(Clone, Eq, Hash, PartialEq)]
struct Address {
    ip: IpAddr,
    mac: String,
}

type Lookup = Result<Option<String>, Arc<Error>>;

struct Host {
    lookup: Lookup,
    expires: Instant,
}

const LOOKUPS: usize = 8;
const LOOKUP_LIMIT: Duration = Duration::from_millis(650);
const NAMED_TTL: Duration = Duration::from_mins(2);
const UNNAMED_TTL: Duration = Duration::from_secs(30);
// getent exits 2 when the address has no name, which isn't a failure
const NOT_FOUND: i32 = 2;

pub(super) async fn read(
    interface: &str,
) -> Result<Vec<Peer>, Error> {
    let output = command::stdout(Invocation {
        program: "ip",
        args: &["-j", "-s", "neighbor", "show", "dev", interface],
        limit: LIMIT,
    })
    .await?;
    _decode(&output)
}

pub(super) fn mark_gateways(
    peers: &mut [Peer],
    gateways: Option<Gateways>,
) {
    for peer in peers {
        peer.gateway = gateways.is_some_and(|gateways| {
            peer.neighbors
                .iter()
                .any(|neighbor| gateways.contains(neighbor.ip))
        });
    }
}

impl Names {
    pub async fn enrich(
        &mut self,
        query: NamesQuery<'_>,
    ) -> Result<(), Arc<Error>> {
        let NamesQuery { network, peers } = query;
        if self._network.as_deref() != Some(network) {
            self._network = Some(network.to_owned());
            self._hosts.clear();
        }
        let now = Instant::now();
        self._hosts.retain(|_, host| host.expires > now);
        let pending: Vec<Address> = _addresses(peers)
            .filter(|address| !self._hosts.contains_key(address))
            .take(LOOKUPS)
            .collect();
        let mut lookups = _spawn(pending);
        while let Some(joined) = lookups.join_next().await {
            let (address, lookup) = joined.context(LookupSnafu)?;
            self._hosts.insert(address, _host(lookup));
        }
        _apply(&self._hosts, peers)
    }
}

fn _decode(json: &[u8]) -> Result<Vec<Peer>, Error> {
    let entries: Vec<CacheEntry> = serde_json::from_slice(json)
        .context(DecodeSnafu {
            what: "neighbor table",
        })?;
    let mut devices = BTreeMap::<String, Vec<Neighbor>>::new();
    let reachable = entries.into_iter().filter(|entry| {
        !entry.neighbor.state.iter().any(|state| state == "FAILED")
    });
    for entry in reachable {
        if let Some(mac) = entry.mac {
            devices.entry(mac).or_default().push(entry.neighbor);
        }
    }
    Ok(devices
        .into_iter()
        .map(|(mac, mut neighbors)| {
            neighbors.sort_by_key(|neighbor| neighbor.ip);
            Peer::new(mac, neighbors)
        })
        .collect())
}

fn _addresses(peers: &[Peer]) -> impl Iterator<Item = Address> + '_ {
    let mut seen = Vec::new();
    peers
        .iter()
        .flat_map(|peer| {
            peer.neighbors.iter().map(|neighbor| Address {
                ip: neighbor.ip,
                mac: peer.mac.clone(),
            })
        })
        .filter(move |address| {
            let fresh = !seen.contains(address);
            if fresh {
                seen.push(address.clone());
            }
            fresh
        })
}

fn _spawn(pending: Vec<Address>) -> JoinSet<(Address, Lookup)> {
    let mut lookups = JoinSet::new();
    for address in pending {
        lookups.spawn(async move {
            let lookup = _resolve(address.ip).await.map_err(Arc::new);
            (address, lookup)
        });
    }
    lookups
}

fn _apply(
    hosts: &HashMap<Address, Host>,
    peers: &mut [Peer],
) -> Result<(), Arc<Error>> {
    let mut failure = None;
    for peer in peers.iter_mut() {
        let lookups = _lookups(hosts, peer);
        failure = failure.or_else(|| _failure(&lookups));
        peer.hostname =
            lookups.into_iter().find_map(Result::unwrap_or_default);
    }
    failure.map_or(Ok(()), Err)
}

fn _lookups(
    hosts: &HashMap<Address, Host>,
    peer: &Peer,
) -> Vec<Lookup> {
    peer.neighbors
        .iter()
        .filter_map(|neighbor| {
            hosts.get(&Address {
                ip: neighbor.ip,
                mac: peer.mac.clone(),
            })
        })
        .map(|host| host.lookup.clone())
        .collect()
}

fn _failure(lookups: &[Lookup]) -> Option<Arc<Error>> {
    lookups
        .iter()
        .find_map(|lookup| lookup.as_ref().err().cloned())
}

fn _host(lookup: Lookup) -> Host {
    let now = Instant::now();
    let ttl = if matches!(lookup, Ok(Some(_))) {
        NAMED_TTL
    } else {
        UNNAMED_TTL
    };
    Host {
        lookup,
        expires: now.checked_add(ttl).unwrap_or(now),
    }
}

async fn _resolve(ip: IpAddr) -> Result<Option<String>, Error> {
    let address = ip.to_string();
    let run = command::output(Invocation {
        program: "getent",
        args: &["hosts", &address],
        limit: LOOKUP_LIMIT,
    })
    .await;
    let output = match run {
        Err(error) if command::uninstalled(&error) => {
            return Ok(None);
        }
        run => run?,
    };
    if output.status.code() == Some(NOT_FOUND) {
        return Ok(None);
    }
    if !output.status.success() {
        return Err(command::exited("getent", &output));
    }
    let text = command::text(&output.stdout, "getent output")?;
    text.lines()
        .map(|line| _name(line, ip))
        .find_map(Result::transpose)
        .transpose()
}

fn _name(line: &str, ip: IpAddr) -> Result<Option<String>, Error> {
    let mut fields = line.split_whitespace();
    let malformed = || {
        MalformedSnafu {
            what: "getent line",
            line,
        }
        .build()
    };
    let resolved: IpAddr = fields
        .next()
        .ok_or_else(malformed)?
        .parse()
        .map_err(|_unparsed| malformed())?;
    let name = fields.next().ok_or_else(malformed)?;
    let named = resolved == ip && name != ip.to_string();
    Ok(named.then(|| name.to_owned()))
}

#[cfg(test)]
#[path = "../../../tests/unit/peers.rs"]
mod tests;
