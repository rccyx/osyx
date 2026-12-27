use crate::{
    bus::{Bus, Endpoint},
    model::{ADAPTER, Device, Snapshot},
};
use error::{DurationSnafu, StartSnafu, StopSnafu};
use snafu::{ResultExt, ensure};
use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};
use tokio::{sync::watch, time::MissedTickBehavior};

pub use error::Error;

mod error;
#[cfg(test)]
#[path = "../../tests/unit/scan.rs"]
mod tests;

const REFRESH: Duration = Duration::from_millis(500);

pub struct Scan<'a> {
    pub adapter: &'a str,
    pub seconds: u64,
    pub baseline: &'a Snapshot,
    pub cancel: watch::Receiver<bool>,
}

pub async fn discover(
    bus: &Bus,
    scan: Scan<'_>,
) -> Result<Vec<Device>, Error> {
    ensure!((1..=120).contains(&scan.seconds), DurationSnafu);
    if *scan.cancel.borrow() {
        return Ok(Vec::new());
    }
    let proxy = bus
        .proxy(Endpoint {
            path: scan.adapter,
            interface: ADAPTER,
        })
        .await?;
    proxy
        .call::<_, _, ()>("StartDiscovery", &())
        .await
        .context(StartSnafu)?;
    let result = _observe(bus, scan).await;
    let cleanup = proxy
        .call::<_, _, ()>("StopDiscovery", &())
        .await
        .context(StopSnafu);
    let devices = result?;
    cleanup?;
    Ok(devices)
}

async fn _observe(
    bus: &Bus,
    mut scan: Scan<'_>,
) -> Result<Vec<Device>, Error> {
    let mut observed = Observed::new(scan.baseline, scan.adapter);
    let mut timer = tokio::time::interval(REFRESH);
    timer.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let deadline =
        tokio::time::sleep(Duration::from_secs(scan.seconds));
    tokio::pin!(deadline);
    loop {
        tokio::select! {
            biased;
            () = &mut deadline => break,
            _ = scan.cancel.changed() => break,
            _ = timer.tick() => observed.update(&bus.snapshot().await?),
        }
    }
    Ok(observed.finish())
}

struct Observed<'a> {
    _adapter: &'a str,
    _before: HashSet<String>,
    _seen: HashMap<String, Device>,
}

impl<'a> Observed<'a> {
    fn new(snapshot: &Snapshot, adapter: &'a str) -> Self {
        let before = snapshot
            .devices
            .iter()
            .filter(|d| d.target.adapter == adapter)
            .map(|d| d.target.path.clone())
            .collect();
        Self {
            _adapter: adapter,
            _before: before,
            _seen: HashMap::new(),
        }
    }

    fn update(&mut self, snapshot: &Snapshot) {
        let seen = snapshot.devices.iter().filter(|device| {
            let path = &device.target.path;
            device.target.adapter == self._adapter
                && (device.rssi.is_some()
                    || !self._before.contains(path)
                    || self._seen.contains_key(path))
        });
        let seen: Vec<_> = seen.cloned().collect();
        for device in seen {
            self._seen.insert(device.target.path.clone(), device);
        }
    }

    fn finish(self) -> Vec<Device> {
        let mut devices: Vec<_> = self._seen.into_values().collect();
        devices.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.target.path.cmp(&b.target.path))
        });
        devices
    }
}
