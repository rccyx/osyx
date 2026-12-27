use super::{
    Execution, Notice,
    bus::{self, Bus, DEVICE, Object},
    flow::{self, AbandonedSnafu, CHECK, Limit, MUTATION},
};
use crate::model::{
    Device, DeviceAction, Known, Network, Outcome, ProfileAction,
    Request,
};
use error::{
    AlreadyConnectedSnafu, ForeignNetworkSnafu,
    InterfaceChangedSnafu, OutsideScanSnafu, PowerMismatchSnafu,
    SetSnafu,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{sync::mpsc::Sender, time::Duration};
use tokio::sync::oneshot;

pub use error::Error;
pub(super) use snapshot::read;

mod agent;
mod error;
mod known;
mod share;
mod snapshot;
mod station;

struct DeviceJob {
    device: Device,
    action: DeviceAction,
    notices: Sender<Notice>,
    cancel: oneshot::Receiver<()>,
}

struct Saved<'a> {
    device: &'a Device,
    known: Known,
    notices: Sender<Notice>,
    cancel: oneshot::Receiver<()>,
}

struct Scan<'a> {
    device: &'a Device,
    cancel: oneshot::Receiver<()>,
}

struct Disconnect<'a> {
    device: &'a Device,
    selected: Option<Network>,
}

struct Power<'a> {
    device: &'a Device,
    enabled: bool,
}

const SCAN: Limit = Limit {
    step: "scan",
    duration: Duration::from_secs(35),
};
const LOOKUP: Limit = Limit {
    step: "saved network lookup",
    duration: Duration::from_secs(5),
};
const SHARE: Limit = Limit {
    step: "QR preparation",
    duration: Duration::from_secs(12),
};

pub(super) async fn execute(
    bus: &Bus,
    execution: Execution,
) -> Result<Outcome, Error> {
    let Execution {
        request,
        notices,
        mut cancel,
    } = execution;
    match request {
        Request::Device { device, action } => {
            let check = flow::within(CHECK, _validate(bus, &device));
            flow::cancellable(&mut cancel, check).await?;
            let job = DeviceJob {
                device: *device,
                action,
                notices,
                cancel,
            };
            _device(bus, job).await
        }
        Request::Profile(action) => _profile(bus, action).await,
    }
}

async fn _device(
    bus: &Bus,
    job: DeviceJob,
) -> Result<Outcome, Error> {
    let DeviceJob {
        device,
        action,
        notices,
        cancel,
    } = job;
    let device = &device;
    match action {
        DeviceAction::Scan => {
            _scan(bus, Scan { device, cancel }).await
        }
        DeviceAction::Connect(network) => {
            let join = station::Join {
                device,
                network: Some(&network),
                name: &network.name,
                notices,
                cancel,
            };
            _join(bus, join).await
        }
        DeviceAction::ConnectSaved(known) => {
            let saved = Saved {
                device,
                known,
                notices,
                cancel,
            };
            _connect_saved(bus, saved).await
        }
        DeviceAction::Hidden(name) => {
            let join = station::Join {
                device,
                network: None,
                name: &name,
                notices,
                cancel,
            };
            _join(bus, join).await
        }
        DeviceAction::Disconnect(selected) => {
            let disconnect = Disconnect { device, selected };
            flow::unconfirmed(MUTATION, _disconnect(bus, disconnect))
                .await
        }
        DeviceAction::Power(enabled) => {
            let power = Power { device, enabled };
            flow::unconfirmed(MUTATION, _power(bus, power)).await
        }
        DeviceAction::Share(share) => {
            let connected = share::Connected { device, share };
            flow::within(SHARE, share::connected(bus, connected))
                .await
        }
    }
}

async fn _profile(
    bus: &Bus,
    action: ProfileAction,
) -> Result<Outcome, Error> {
    match action {
        ProfileAction::Forget(known) => {
            flow::unconfirmed(MUTATION, known::forget(bus, &known))
                .await?;
            Ok(Outcome::Forgot { name: known.name })
        }
        ProfileAction::Autoconnect(change) => {
            let update = known::autoconnect(bus, &change);
            flow::unconfirmed(MUTATION, update).await?;
            Ok(Outcome::Autoconnect(change.enabled))
        }
        ProfileAction::Share(known) => {
            flow::within(SHARE, share::saved(bus, &known)).await
        }
    }
}

async fn _scan(bus: &Bus, scan: Scan<'_>) -> Result<Outcome, Error> {
    let Scan { device, cancel } = scan;
    let finished =
        flow::unconfirmed(SCAN, station::scan(bus, device));
    tokio::select! {
        biased;
        _ = cancel => {
            return Err(AbandonedSnafu { step: SCAN.step }.build().into());
        }
        scanned = finished => scanned?,
    }
    Ok(Outcome::Scanned)
}

async fn _join(
    bus: &Bus,
    join: station::Join<'_>,
) -> Result<Outcome, Error> {
    let foreign = join
        .network
        .is_some_and(|network| network.device != join.device.path);
    ensure!(!foreign, ForeignNetworkSnafu);
    let name = join.name.to_owned();
    station::connect(bus, join).await?;
    Ok(Outcome::Connected { name })
}

async fn _connect_saved(
    bus: &Bus,
    saved: Saved<'_>,
) -> Result<Outcome, Error> {
    let Saved {
        device,
        known,
        notices,
        mut cancel,
    } = saved;
    let lookup = flow::within(LOOKUP, read(bus));
    let snapshot = flow::cancellable(&mut cancel, lookup).await?;
    let network = snapshot
        .networks
        .iter()
        .find(|network| {
            network.device == device.path
                && network.matches_profile(&known)
        })
        .context(OutsideScanSnafu)?;
    ensure!(!network.connected, AlreadyConnectedSnafu);
    let join = station::Join {
        device,
        network: Some(network),
        name: &network.name,
        notices,
        cancel,
    };
    _join(bus, join).await
}

async fn _disconnect(
    bus: &Bus,
    disconnect: Disconnect<'_>,
) -> Result<Outcome, Error> {
    let Disconnect { device, selected } = disconnect;
    if let Some(selected) = selected {
        let snapshot = read(bus).await?;
        selected.require_connection(snapshot.connected(device))?;
    }
    station::disconnect(bus, device).await?;
    Ok(Outcome::Disconnected)
}

async fn _power(
    bus: &Bus,
    power: Power<'_>,
) -> Result<Outcome, Error> {
    let Power { device, enabled } = power;
    let proxy = bus
        .proxy(Object {
            path: &device.path,
            interface: DEVICE,
        })
        .await?;
    proxy
        .set_property("Powered", enabled)
        .await
        .context(SetSnafu { name: "Powered" })?;
    let observed: bool = bus::get(&proxy, "Powered").await?;
    ensure!(observed == enabled, PowerMismatchSnafu);
    Ok(Outcome::Power(enabled))
}

async fn _validate(bus: &Bus, device: &Device) -> Result<(), Error> {
    let proxy = bus
        .proxy(Object {
            path: &device.path,
            interface: DEVICE,
        })
        .await?;
    let name: String = bus::get(&proxy, "Name").await?;
    let address: String = bus::get(&proxy, "Address").await?;
    ensure!(
        name == device.name && address == device.address,
        InterfaceChangedSnafu
    );
    Ok(())
}
