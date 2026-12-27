use crate::{
    agent::{self, Registration},
    bus::{Bus, Endpoint},
    info::{self, Info},
    model::{ADAPTER, DEVICE, Device, Target},
    scan::{self, Scan},
    worker::Notice,
};
use error::{
    BlockedSnafu, CanceledSnafu, ControlSnafu, ForeignSnafu,
    MethodSnafu, PathSnafu, PropertySnafu, RemovedSnafu,
    TimedOutSnafu,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{sync::mpsc::Sender, time::Duration};
use tokio::sync::watch;
use zbus::{OwnedObjectPath, Proxy};

pub use error::Error;

mod error;

const LINK_WAIT: Duration = Duration::from_secs(90);
const CANCEL_WAIT: Duration = Duration::from_secs(5);

struct Setting<T> {
    name: &'static str,
    value: T,
}

#[derive(Debug)]
pub enum Change {
    Pair,
    Connect,
    Disconnect,
    Forget,
    Rename(String),
    Trust(bool),
    Block(bool),
    Info,
}

#[derive(Debug)]
pub enum Action {
    Scan(u64),
    Power(bool),
    Discoverable(bool),
    Pairable(bool),
    Device { target: Target, change: Change },
}

#[derive(Debug)]
pub struct Request {
    pub adapter: String,
    pub action: Action,
}

pub enum Outcome {
    Done,
    Info(Info),
    Scan(Vec<Device>),
}

pub struct Execution {
    pub request: Request,
    pub notices: Sender<Notice>,
    pub cancel: watch::Receiver<bool>,
}

pub async fn execute(
    bus: &Bus,
    execution: Execution,
) -> Result<Outcome, Error> {
    let Execution {
        request,
        notices,
        mut cancel,
    } = execution;
    let snapshot = bus.snapshot().await?;
    let adapter = snapshot
        .adapters
        .iter()
        .find(|a| a.path == request.adapter)
        .context(RemovedSnafu)?;
    let proxy = bus
        .proxy(Endpoint {
            path: &adapter.path,
            interface: ADAPTER,
        })
        .await?;
    let setting = match request.action {
        Action::Power(value) => Setting {
            name: "Powered",
            value,
        },
        Action::Discoverable(value) => Setting {
            name: "Discoverable",
            value,
        },
        Action::Pairable(value) => Setting {
            name: "Pairable",
            value,
        },
        Action::Scan(seconds) => {
            let scan = Scan {
                seconds,
                cancel,
                adapter: &adapter.path,
                baseline: &snapshot,
            };
            let devices = scan::discover(bus, scan).await?;
            return Ok(Outcome::Scan(devices));
        }
        Action::Device { target, change } => {
            ensure!(target.adapter == adapter.path, ForeignSnafu);
            let device = snapshot.verify(&target)?;
            return _device(
                bus,
                DeviceExecution {
                    device,
                    change,
                    notices,
                    cancel: &mut cancel,
                },
            )
            .await;
        }
    };
    _set(&proxy, setting).await?;
    Ok(Outcome::Done)
}

struct DeviceExecution<'a> {
    device: &'a Device,
    change: Change,
    notices: Sender<Notice>,
    cancel: &'a mut watch::Receiver<bool>,
}

async fn _device(
    bus: &Bus,
    execution: DeviceExecution<'_>,
) -> Result<Outcome, Error> {
    let DeviceExecution {
        device,
        change,
        notices,
        cancel,
    } = execution;
    let proxy = bus
        .proxy(Endpoint {
            path: &device.target.path,
            interface: DEVICE,
        })
        .await?;
    let setting = match change {
        Change::Trust(value) => Setting {
            name: "Trusted",
            value,
        },
        Change::Block(value) => Setting {
            name: "Blocked",
            value,
        },
        Change::Pair | Change::Connect => {
            ensure!(!device.security.blocked, BlockedSnafu);
            let link = Link {
                device,
                connect: matches!(change, Change::Connect),
                notices,
                cancel,
            };
            _link(bus, link).await?;
            return Ok(Outcome::Done);
        }
        Change::Disconnect => {
            return _call(&proxy, "Disconnect")
                .await
                .map(|()| Outcome::Done);
        }
        Change::Forget => {
            return _forget(bus, device)
                .await
                .map(|()| Outcome::Done);
        }
        Change::Rename(name) => {
            return _rename(&proxy, name)
                .await
                .map(|()| Outcome::Done);
        }
        Change::Info => {
            return Ok(Outcome::Info(info::read(bus, device).await?));
        }
    };
    _set(&proxy, setting).await?;
    Ok(Outcome::Done)
}

async fn _forget(bus: &Bus, device: &Device) -> Result<(), Error> {
    let path = device.target.path.as_str();
    let object = OwnedObjectPath::try_from(path)
        .context(PathSnafu { path })?;
    bus.proxy(Endpoint {
        path: &device.target.adapter,
        interface: ADAPTER,
    })
    .await?
    .call::<_, _, ()>("RemoveDevice", &(object,))
    .await
    .context(MethodSnafu {
        method: "RemoveDevice",
    })
}

// an empty name is allowed and makes BlueZ restore the original alias
async fn _rename(
    proxy: &Proxy<'_>,
    name: String,
) -> Result<(), Error> {
    ensure!(!name.chars().any(char::is_control), ControlSnafu);
    let alias = Setting {
        name: "Alias",
        value: name,
    };
    _set(proxy, alias).await
}

async fn _call(
    proxy: &Proxy<'_>,
    method: &'static str,
) -> Result<(), Error> {
    proxy
        .call::<_, _, ()>(method, &())
        .await
        .context(MethodSnafu { method })
}

async fn _set<T>(
    proxy: &Proxy<'_>,
    setting: Setting<T>,
) -> Result<(), Error>
where
    T: zbus::export::serde::Serialize + zbus::Type + Send + Sync,
{
    let Setting { name, value } = setting;
    proxy
        .set_property(name, value)
        .await
        .context(PropertySnafu { name })
}

struct Link<'a> {
    device: &'a Device,
    connect: bool,
    notices: Sender<Notice>,
    cancel: &'a mut watch::Receiver<bool>,
}

// pairing registers a one shot agent for the prompts, and it's
// unregistered whether or not pairing worked
async fn _link(bus: &Bus, link: Link<'_>) -> Result<(), Error> {
    let proxy = bus
        .proxy(Endpoint {
            path: &link.device.target.path,
            interface: DEVICE,
        })
        .await?;
    if !link.device.paired && !link.device.bonded.unwrap_or(false) {
        agent::register(
            bus,
            Registration {
                device: link.device,
                notices: link.notices,
            },
        )
        .await?;
        let result = _link_call(
            &proxy,
            Call {
                method: "Pair",
                cancel_method: "CancelPairing",
                cancel: link.cancel,
            },
        )
        .await;
        let cleanup = agent::unregister(bus).await;
        result?;
        cleanup?;
    }
    if link.connect && !link.device.connected {
        let current = bus.snapshot().await?;
        if !current.verify(&link.device.target)?.connected {
            _link_call(
                &proxy,
                Call {
                    method: "Connect",
                    cancel_method: "Disconnect",
                    cancel: link.cancel,
                },
            )
            .await?;
        }
    }
    Ok(())
}

struct Call<'a> {
    method: &'static str,
    cancel_method: &'static str,
    cancel: &'a mut watch::Receiver<bool>,
}

// a timed out or canceled call is followed by its cancel method so
// BlueZ doesn't keep the half finished link around
async fn _link_call(
    proxy: &Proxy<'_>,
    call: Call<'_>,
) -> Result<(), Error> {
    let Call {
        method,
        cancel_method,
        cancel,
    } = call;
    ensure!(!*cancel.borrow(), CanceledSnafu);
    let response = _call(proxy, method);
    let failure = tokio::select! {
        response = tokio::time::timeout(LINK_WAIT, response) => {
            match response {
                Ok(result) => return result,
                Err(_) => TimedOutSnafu.build(),
            }
        },
        _ = cancel.wait_for(|value| *value) => CanceledSnafu.build(),
    };
    let stop = proxy.call::<_, _, ()>(cancel_method, &());
    let _stopped = tokio::time::timeout(CANCEL_WAIT, stop).await;
    Err(failure)
}

pub const fn toggle(device: &Device) -> Change {
    if device.connected {
        Change::Disconnect
    } else {
        Change::Connect
    }
}
