use serde::{Deserialize, Serialize};
use snafu::{OptionExt, ResultExt, Snafu};
use std::{collections::BTreeMap, num::ParseIntError};

#[cfg(test)]
#[path = "../../tests/unit/status.rs"]
mod tests;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Status {
    pub profile: Option<String>,
    pub peers: Vec<Peer>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Peer {
    pub public_key: String,
    pub endpoint: String,
    pub handshake: u64,
    pub received: u64,
    pub sent: u64,
}

pub(super) struct Reports {
    pub endpoints: String,
    pub handshakes: String,
    pub transfer: String,
}

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("invalid WireGuard status row {row:?}"))]
    Row { row: String },

    #[snafu(display("WireGuard peers changed while reading status"))]
    Changed,

    #[snafu(display("invalid WireGuard {field} {value:?}"))]
    Number {
        field: &'static str,
        value: String,
        source: ParseIntError,
    },
}

pub(super) fn parse(reports: &Reports) -> Result<Vec<Peer>, Error> {
    let mut peers = BTreeMap::new();
    for row in reports.endpoints.lines() {
        let [key, endpoint] = _fields(row)?;
        peers.insert(
            key.to_owned(),
            Peer {
                public_key: key.to_owned(),
                endpoint: endpoint.to_owned(),
                ..Peer::default()
            },
        );
    }
    for row in reports.handshakes.lines() {
        let [key, handshake] = _fields(row)?;
        _peer(&mut peers, key)?.handshake =
            _number(handshake, "handshake timestamp")?;
    }
    for row in reports.transfer.lines() {
        let [key, received, sent] = _fields(row)?;
        let peer = _peer(&mut peers, key)?;
        peer.received = _number(received, "received bytes")?;
        peer.sent = _number(sent, "sent bytes")?;
    }
    Ok(peers.into_values().collect())
}

fn _fields<const N: usize>(row: &str) -> Result<[&str; N], Error> {
    row.split_whitespace()
        .collect::<Vec<_>>()
        .try_into()
        .ok()
        .context(RowSnafu { row })
}

fn _peer<'a>(
    peers: &'a mut BTreeMap<String, Peer>,
    key: &str,
) -> Result<&'a mut Peer, Error> {
    peers.get_mut(key).context(ChangedSnafu)
}

fn _number(value: &str, field: &'static str) -> Result<u64, Error> {
    value.parse().context(NumberSnafu { field, value })
}
