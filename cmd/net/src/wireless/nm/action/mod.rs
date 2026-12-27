use super::{
    DEVICE, Error, WIFI, devices,
    error::{
        CallSnafu, GlobalSwitchSnafu, InterfaceChangedSnafu,
        NmcliFailedSnafu, NmcliSnafu, PowerMismatchSnafu, SetSnafu,
    },
    profile, proxy, radio, root, share,
};
use crate::{
    model::{
        Autoconnect, Device, DeviceAction, Known, Network, Outcome,
        ProfileAction, Request,
    },
    wireless::{
        Execution, Notice,
        bus::{self, Bus, Object, Properties},
        flow::{self, AbandonedSnafu, CHECK, Limit, MUTATION},
    },
};
use snafu::{ResultExt, ensure};
use std::{sync::mpsc::Sender, time::Duration};
use tokio::{process::Command, sync::oneshot, time::sleep};
use zbus::Proxy;

mod activation;
mod join;
mod settings;

struct DeviceJob {
    device: Device,
    action: DeviceAction,
    notices: Sender<Notice>,
    cancel: oneshot::Receiver<()>,
}

struct Scan<'a> {
    device: &'a Device,
    ssid: Option<&'a str>,
}

struct Watch<'a> {
    device: &'a Device,
    cancel: oneshot::Receiver<()>,
}

struct Disconnect<'a> {
    device: &'a Device,
    selected: Option<Network>,
}

const SCAN: Limit = Limit {
    step: "scan",
    duration: Duration::from_secs(30),
};
const POLL: Duration = Duration::from_millis(250);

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

async fn scan(bus: &Bus, scan: Scan<'_>) -> Result<(), Error> {
    let proxy = proxy(
        bus,
        Object {
            path: &scan.device.path,
            interface: WIFI,
        },
    )
    .await?;
    let previous: i64 = bus::get(&proxy, "LastScan").await?;
    let mut options = Properties::new();
    if let Some(ssid) = scan.ssid {
        let ssids = vec![ssid.as_bytes().to_vec()];
        options.insert("ssids".into(), super::variant(ssids)?);
    }
    proxy
        .call::<_, _, ()>("RequestScan", &(options,))
        .await
        .context(CallSnafu {
            method: "RequestScan",
        })?;
    flow::unconfirmed(SCAN, _scanned(&proxy, previous)).await
}

async fn _scanned(
    proxy: &Proxy<'_>,
    previous: i64,
) -> Result<(), Error> {
    loop {
        sleep(POLL).await;
        if bus::get::<i64>(proxy, "LastScan").await? != previous {
            return Ok(());
        }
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
    let target = match action {
        DeviceAction::Connect(network) => {
            join::Target::Visible(network)
        }
        DeviceAction::ConnectSaved(known) => {
            join::Target::Saved(known)
        }
        DeviceAction::Hidden(name) => join::Target::Hidden(name),
        DeviceAction::Scan => {
            return _scan(bus, Watch { device, cancel }).await;
        }
        DeviceAction::Disconnect(selected) => {
            let disconnect =
                _disconnect(bus, Disconnect { device, selected });
            return flow::unconfirmed(MUTATION, disconnect).await;
        }
        DeviceAction::Power(enabled) => {
            return flow::unconfirmed(MUTATION, _power(bus, enabled))
                .await;
        }
        DeviceAction::Share(share) => {
            let connected = share::Connected { device, share };
            return flow::within(
                MUTATION,
                share::connected(bus, connected),
            )
            .await;
        }
    };
    let join = join::Join {
        device,
        target,
        notices,
        cancel,
    };
    join::connect(bus, join).await
}

async fn _scan(
    bus: &Bus,
    watch: Watch<'_>,
) -> Result<Outcome, Error> {
    let Watch { device, cancel } = watch;
    tokio::select! {
        biased;
        _ = cancel => {
            return Err(AbandonedSnafu { step: SCAN.step }.build().into());
        }
        scanned = scan(bus, Scan { device, ssid: None }) => scanned?,
    }
    Ok(Outcome::Scanned)
}

async fn _profile(
    bus: &Bus,
    action: ProfileAction,
) -> Result<Outcome, Error> {
    match action {
        ProfileAction::Forget(known) => {
            flow::unconfirmed(MUTATION, _forget(bus, &known)).await?;
            Ok(Outcome::Forgot { name: known.name })
        }
        ProfileAction::Autoconnect(change) => {
            flow::unconfirmed(MUTATION, _autoconnect(bus, &change))
                .await?;
            Ok(Outcome::Autoconnect(change.enabled))
        }
        ProfileAction::Share(known) => {
            flow::within(MUTATION, share::saved(bus, &known)).await
        }
    }
}

async fn _forget(bus: &Bus, known: &Known) -> Result<(), Error> {
    profile::checked(bus, known)
        .await?
        .connection
        .call::<_, _, ()>("Delete", &())
        .await
        .context(CallSnafu { method: "Delete" })
}

async fn _disconnect(
    bus: &Bus,
    disconnect: Disconnect<'_>,
) -> Result<Outcome, Error> {
    let Disconnect { device, selected } = disconnect;
    if let Some(selected) = selected {
        let snapshot = super::read(bus).await?;
        selected.require_connection(snapshot.connected(device))?;
    }
    proxy(
        bus,
        Object {
            path: &device.path,
            interface: DEVICE,
        },
    )
    .await?
    .call::<_, _, ()>("Disconnect", &())
    .await
    .context(CallSnafu {
        method: "Disconnect",
    })?;
    Ok(Outcome::Disconnected)
}

async fn _power(bus: &Bus, enabled: bool) -> Result<Outcome, Error> {
    ensure!(devices(bus).await?.len() == 1, GlobalSwitchSnafu);
    let manager = root(bus).await?;
    manager
        .set_property("WirelessEnabled", enabled)
        .await
        .context(SetSnafu {
            name: "WirelessEnabled",
        })?;
    let observed: bool =
        bus::get(&manager, "WirelessEnabled").await?;
    ensure!(observed == enabled, PowerMismatchSnafu);
    Ok(Outcome::Power(enabled))
}

// NetworkManager rejects AutoConnect through Update without the whole
// settings map, so nmcli rewrites just that key
async fn _autoconnect(
    bus: &Bus,
    change: &Autoconnect,
) -> Result<(), Error> {
    let Autoconnect { known, enabled } = change;
    profile::checked(bus, known).await?;
    let path = known.path.as_str();
    let value = if *enabled { "yes" } else { "no" };
    let output = Command::new("nmcli")
        .args(["connection", "modify", "path", path])
        .args(["connection.autoconnect", value])
        .env("LC_ALL", "C")
        .kill_on_drop(true)
        .output()
        .await
        .context(NmcliSnafu)?;
    ensure!(
        output.status.success(),
        NmcliFailedSnafu {
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).trim(),
        }
    );
    Ok(())
}

async fn _validate(
    bus: &Bus,
    reviewed: &Device,
) -> Result<(), Error> {
    let current = radio::radio(bus, &reviewed.path)
        .await?
        .device(reviewed.powered)?;
    ensure!(
        current.name == reviewed.name
            && current.address == reviewed.address,
        InterfaceChangedSnafu
    );
    Ok(())
}
