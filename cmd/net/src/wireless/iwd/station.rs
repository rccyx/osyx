use super::{
    Notice, agent,
    error::{
        AttemptSnafu, CallSnafu, CleanupSnafu, CloseSnafu, Error,
        NetworkChangedSnafu, NotStationSnafu, OpenSnafu,
        ReleaseSnafu, TransitionSnafu,
    },
};
use crate::{
    model::{Device, LinkState, Network, validate_ssid},
    wireless::{
        bus::{self, Bus, NETWORK, Object, STATION},
        flow::{self, Limit},
    },
};
use snafu::{IntoError, ResultExt, ensure};
use std::{sync::mpsc::Sender, time::Duration};
use tokio::{sync::oneshot, time::sleep};
use zbus::{OwnedObjectPath, Proxy};

pub(super) struct Join<'a> {
    pub device: &'a Device,
    pub network: Option<&'a Network>,
    pub name: &'a str,
    pub notices: Sender<Notice>,
    pub cancel: oneshot::Receiver<()>,
}

struct Session {
    bus: Bus,
    owner: String,
}

struct Prepare<'a> {
    device: &'a Device,
    agent: agent::Target,
}

struct Attempt<'a> {
    owner: &'a str,
    device: &'a Device,
    network: Option<&'a Network>,
    name: &'a str,
}

struct Stop<'a> {
    owner: &'a str,
    device: &'a Device,
}

struct Owned<'a> {
    owner: &'a str,
    path: &'a str,
    interface: &'static str,
}

struct Settle<'a> {
    device: &'a Device,
    attempt: Result<(), Error>,
}

const POLL: Duration = Duration::from_millis(200);
const STATE: Limit = Limit {
    step: "station state lookup",
    duration: Duration::from_secs(4),
};
const AGENT_BUS: Limit = Limit {
    step: "authentication bus connection",
    duration: Duration::from_secs(4),
};
const REGISTER: Limit = Limit {
    step: "authentication agent registration",
    duration: Duration::from_secs(5),
};
const STOP: Limit = Limit {
    step: "station cancellation",
    duration: Duration::from_secs(3),
};
const RELEASE: Limit = Limit {
    step: "authentication agent release",
    duration: Duration::from_secs(3),
};

pub(super) async fn scan(
    bus: &Bus,
    device: &Device,
) -> Result<(), Error> {
    let proxy = _station(bus, device).await?;
    let scanning: bool = bus::get(&proxy, "Scanning").await?;
    if !scanning {
        proxy
            .call::<_, _, ()>("Scan", &())
            .await
            .context(CallSnafu { method: "Scan" })?;
    }
    loop {
        sleep(POLL).await;
        if !bus::get::<bool>(&proxy, "Scanning").await? {
            return Ok(());
        }
    }
}

pub(super) async fn disconnect(
    bus: &Bus,
    device: &Device,
) -> Result<(), Error> {
    _station(bus, device)
        .await?
        .call::<_, _, ()>("Disconnect", &())
        .await
        .context(CallSnafu {
            method: "Disconnect",
        })
}

pub(super) async fn connect(
    bus: &Bus,
    join: Join<'_>,
) -> Result<(), Error> {
    let Join {
        device,
        network,
        name,
        notices,
        mut cancel,
    } = join;
    validate_ssid(name)?;
    ensure!(device.station && device.powered, NotStationSnafu);
    let prepare = _prepare(
        bus,
        Prepare {
            device,
            agent: agent::Target {
                ssid: name.to_owned(),
                device: device.path.clone(),
                network: network.map(|network| network.path.clone()),
                notices,
            },
        },
    );
    let session = flow::cancellable(&mut cancel, prepare).await?;
    let attempt = _attempt(
        &session.bus,
        Attempt {
            owner: &session.owner,
            device,
            network,
            name,
        },
    );
    let attempt = flow::attended(&mut cancel, attempt).await;
    _settle(session, Settle { device, attempt }).await
}

async fn _prepare(
    bus: &Bus,
    prepare: Prepare<'_>,
) -> Result<Session, Error> {
    let Prepare { device, agent } = prepare;
    let state = flow::within(STATE, _state(bus, device)).await?;
    ensure!(
        !state.is_transition(),
        TransitionSnafu {
            state: state.as_str()
        }
    );
    let session_bus = flow::within(AGENT_BUS, async {
        Ok::<_, Error>(Bus::open().await?)
    })
    .await?;
    let registration = agent::register(&session_bus, agent);
    let owner = flow::within(REGISTER, registration).await?;
    Ok(Session {
        bus: session_bus,
        owner,
    })
}

// the primary failure stays the cause. a failed cancellation check or a
// stuck agent rides along so the reader knows to look at the link
async fn _settle(
    session: Session,
    settle: Settle<'_>,
) -> Result<(), Error> {
    let Settle { device, attempt } = settle;
    let interrupted = matches!(attempt, Err(Error::Flow { .. }));
    let cancellation = if interrupted {
        let stop = _stop(
            &session.bus,
            Stop {
                owner: &session.owner,
                device,
            },
        );
        flow::within(STOP, stop).await.err().map(Box::new)
    } else {
        None
    };
    let cleanup = _release(session).await.err().map(Box::new);
    match (attempt, cleanup) {
        (Ok(()), None) => Ok(()),
        (Ok(()), Some(cleanup)) => {
            Err(CleanupSnafu.into_error(cleanup))
        }
        (Err(error), None) if cancellation.is_none() => Err(error),
        (Err(error), cleanup) => Err(AttemptSnafu {
            cancellation,
            cleanup,
        }
        .into_error(Box::new(error))),
    }
}

async fn _attempt(
    bus: &Bus,
    attempt: Attempt<'_>,
) -> Result<(), Error> {
    let Attempt {
        owner,
        device,
        network,
        name,
    } = attempt;
    let Some(network) = network else {
        let owned = Owned {
            owner,
            path: &device.path,
            interface: STATION,
        };
        return _owned(bus, owned)
            .await?
            .call::<_, _, ()>("ConnectHiddenNetwork", &(name,))
            .await
            .context(CallSnafu {
                method: "ConnectHiddenNetwork",
            });
    };
    let owned = Owned {
        owner,
        path: &network.path,
        interface: NETWORK,
    };
    let proxy = _owned(bus, owned).await?;
    let current: String = bus::get(&proxy, "Name").await?;
    let security: String = bus::get(&proxy, "Type").await?;
    let owner_device: OwnedObjectPath =
        bus::get(&proxy, "Device").await?;
    ensure!(
        current == network.name
            && security == network.security.as_str()
            && owner_device.as_str() == device.path,
        NetworkChangedSnafu
    );
    proxy
        .call::<_, _, ()>("Connect", &())
        .await
        .context(CallSnafu { method: "Connect" })
}

async fn _stop(bus: &Bus, stop: Stop<'_>) -> Result<(), Error> {
    let Stop { owner, device } = stop;
    let owned = Owned {
        owner,
        path: &device.path,
        interface: STATION,
    };
    let proxy = _owned(bus, owned).await?;
    let state: String = bus::get(&proxy, "State").await?;
    if !matches!(
        LinkState::parse(&state),
        LinkState::Connecting | LinkState::Roaming
    ) {
        return Ok(());
    }
    proxy.call::<_, _, ()>("Disconnect", &()).await.context(
        CallSnafu {
            method: "Disconnect",
        },
    )
}

// closing the connection drops the agent on iwd's side too, so either step
// succeeding is enough
async fn _release(session: Session) -> Result<(), Error> {
    let Session { bus, owner } = session;
    let unregister =
        flow::within(RELEASE, agent::unregister(&bus, &owner)).await;
    let close = flow::within(RELEASE, async {
        bus.connection.close().await.context(CloseSnafu)
    })
    .await;
    match (unregister, close) {
        (Err(unregister), Err(close)) => Err(ReleaseSnafu {
            close: Box::new(close),
        }
        .into_error(Box::new(unregister))),
        _ => Ok(()),
    }
}

async fn _owned(
    bus: &Bus,
    owned: Owned<'_>,
) -> Result<Proxy<'static>, Error> {
    let Owned {
        owner,
        path,
        interface,
    } = owned;
    Proxy::new_owned(
        bus.connection.clone(),
        owner.to_owned(),
        path.to_owned(),
        interface,
    )
    .await
    .context(OpenSnafu { interface })
}

async fn _state(
    bus: &Bus,
    device: &Device,
) -> Result<LinkState, Error> {
    let proxy = _station(bus, device).await?;
    let state: String = bus::get(&proxy, "State").await?;
    Ok(LinkState::parse(&state))
}

async fn _station(
    bus: &Bus,
    device: &Device,
) -> Result<Proxy<'static>, Error> {
    Ok(bus
        .proxy(Object {
            path: &device.path,
            interface: STATION,
        })
        .await?)
}
