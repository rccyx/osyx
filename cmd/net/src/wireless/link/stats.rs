use super::{
    command::{self, Invocation, LIMIT},
    error::{CountSnafu, DecodeSnafu, Error, MissingSnafu},
};
use crate::model::{Diagnostics, Traffic};
use serde::Deserialize;
use snafu::{OptionExt, ResultExt};
use std::{
    net::IpAddr,
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
pub(super) struct Gateways {
    _v4: Option<IpAddr>,
    _v6: Option<IpAddr>,
}

pub(super) struct Sample {
    _time: Instant,
    _index: u32,
    _counters: Counters,
}

#[derive(Deserialize)]
struct Route {
    gateway: Option<IpAddr>,
    metric: Option<u32>,
}

#[derive(Deserialize)]
struct Interface {
    ifindex: u32,
    stats64: Counters,
}

#[derive(Deserialize)]
struct Counters {
    rx: Bytes,
    tx: Bytes,
}

#[derive(Deserialize)]
struct Bytes {
    bytes: u64,
}

struct Family<'a> {
    flag: &'static str,
    interface: &'a str,
}

const RECENT: Duration = Duration::from_secs(6);
const IW_LIMIT: Duration = Duration::from_secs(1);
const BYTES_PER_MB: f64 = 1_000_000.0;

pub(super) async fn gateways(
    interface: &str,
) -> Result<Gateways, Error> {
    let (v4, v6) = tokio::try_join!(
        _gateway(Family {
            flag: "-4",
            interface
        }),
        _gateway(Family {
            flag: "-6",
            interface
        }),
    )?;
    Ok(Gateways { _v4: v4, _v6: v6 })
}

pub(super) async fn sample(interface: &str) -> Result<Sample, Error> {
    let bytes = command::stdout(Invocation {
        program: "ip",
        args: &["-j", "-s", "link", "show", "dev", interface],
        limit: LIMIT,
    })
    .await?;
    let mut interfaces: Vec<Interface> =
        serde_json::from_slice(&bytes).context(DecodeSnafu {
            what: "interface counters",
        })?;
    let interface = interfaces.pop().context(MissingSnafu {
        what: "interface counters",
    })?;
    Ok(Sample {
        _time: Instant::now(),
        _index: interface.ifindex,
        _counters: interface.stats64,
    })
}

pub(super) async fn station(
    diagnostics: &mut Diagnostics,
    interface: &str,
) -> Result<(), Error> {
    let Some(bssid) = &diagnostics.bssid else {
        return Ok(());
    };
    let read = command::stdout(Invocation {
        program: "iw",
        args: &["dev", interface, "station", "get", bssid],
        limit: IW_LIMIT,
    })
    .await;
    let bytes = match read {
        Err(error) if command::uninstalled(&error) => return Ok(()),
        read => read?,
    };
    let text = command::text(&bytes, "Wi-Fi station statistics")?;
    if let Some(signal) = _field(text, "signal") {
        let what = "iw signal";
        diagnostics.rssi =
            Some(signal.parse().context(CountSnafu { what })?);
    }
    Ok(())
}

impl Gateways {
    pub fn primary(self) -> Option<IpAddr> {
        self._v4.or(self._v6)
    }

    pub fn contains(self, address: IpAddr) -> bool {
        self._v4 == Some(address) || self._v6 == Some(address)
    }
}

impl Sample {
    pub fn is_recent(&self) -> bool {
        self._time.elapsed() <= RECENT
    }

    pub fn traffic(&self, previous: &Self) -> Option<Traffic> {
        let elapsed =
            self._time.checked_duration_since(previous._time)?;
        if self._index != previous._index || elapsed.is_zero() {
            return None;
        }
        let seconds = elapsed.as_secs_f64();
        let rx = &self._counters.rx;
        let tx = &self._counters.tx;
        Some(Traffic {
            rx_mb_per_sec: _rate(
                rx.bytes.checked_sub(previous._counters.rx.bytes)?,
                seconds,
            ),
            tx_mb_per_sec: _rate(
                tx.bytes.checked_sub(previous._counters.tx.bytes)?,
                seconds,
            ),
        })
    }
}

fn _field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|line| {
        let (name, value) = line.trim().split_once(':')?;
        (name == key).then(|| value.split_whitespace().next())?
    })
}

async fn _gateway(
    family: Family<'_>,
) -> Result<Option<IpAddr>, Error> {
    let Family { flag, interface } = family;
    let bytes = command::stdout(Invocation {
        program: "ip",
        args: &[
            "-j", flag, "route", "show", "default", "dev", interface,
        ],
        limit: LIMIT,
    })
    .await?;
    let routes: Vec<Route> =
        serde_json::from_slice(&bytes).context(DecodeSnafu {
            what: "default routes",
        })?;
    Ok(routes
        .into_iter()
        .filter(|route| route.gateway.is_some())
        .min_by_key(|route| route.metric.unwrap_or_default())
        .and_then(|route| route.gateway))
}

#[expect(
    clippy::cast_precision_loss,
    reason = "convert sampled byte deltas to a display rate"
)]
fn _rate(bytes: u64, seconds: f64) -> f64 {
    bytes as f64 / BYTES_PER_MB / seconds
}
