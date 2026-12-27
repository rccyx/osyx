use super::{
    Error, Execution,
    bus::Bus,
    flow::{self, Limit},
    iwd,
    link::{Observer, SnapshotView, View},
    nm,
};
use crate::model::{Outcome, Snapshot};
use std::time::Duration;

// the backend that owns Wi-Fi right now, NetworkManager or bare iwd
pub(super) struct Host<'a> {
    pub bus: &'a Bus,
    pub managed: bool,
}

pub(super) struct Survey<'a> {
    pub host: &'a Host<'a>,
    pub observer: &'a mut Observer,
    pub view: &'a View,
}

const SNAPSHOT: Limit = Limit {
    step: "Wi-Fi snapshot",
    duration: Duration::from_secs(5),
};
const OWNERSHIP: Limit = Limit {
    step: "Wi-Fi ownership check",
    duration: Duration::from_secs(3),
};
const CONNECTION: Limit = Limit {
    step: "system D-Bus connection",
    duration: Duration::from_secs(3),
};

impl Host<'_> {
    pub async fn snapshot(&self) -> Result<Snapshot, Error> {
        let mut observed =
            flow::within(SNAPSHOT, self._read()).await?;
        observed.sort();
        Ok(observed)
    }

    pub async fn execute(
        &self,
        execution: Execution,
    ) -> Result<Outcome, Error> {
        if self.managed {
            return Ok(nm::execute(self.bus, execution).await?);
        }
        Ok(iwd::execute(self.bus, execution).await?)
    }

    async fn _read(&self) -> Result<Snapshot, Error> {
        if self.managed {
            return Ok(nm::read(self.bus).await?);
        }
        Ok(iwd::read(self.bus).await?)
    }
}

pub(super) async fn survey(
    survey: Survey<'_>,
) -> Result<Snapshot, Error> {
    let Survey {
        host,
        observer,
        view,
    } = survey;
    let mut snapshot = host.snapshot().await?;
    observer
        .read(SnapshotView {
            snapshot: &mut snapshot,
            view,
        })
        .await;
    Ok(snapshot)
}

pub(super) async fn connect(
    cache: &mut Option<Bus>,
) -> Result<Host<'_>, Error> {
    let bus = _connection(cache).await?;
    let managed = flow::within(OWNERSHIP, nm::owns_wifi(bus)).await?;
    Ok(Host { bus, managed })
}

async fn _connection(cache: &mut Option<Bus>) -> Result<&Bus, Error> {
    if cache.as_ref().is_some_and(|bus| bus.connection.is_closed()) {
        *cache = None;
    }
    if let Some(bus) = cache {
        return Ok(bus);
    }
    let bus = flow::within(CONNECTION, async {
        Ok::<_, Error>(Bus::open().await?)
    })
    .await?;
    Ok(cache.insert(bus))
}
