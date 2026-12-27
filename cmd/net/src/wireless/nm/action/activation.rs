use crate::wireless::{
    bus::{self, Bus, Object},
    flow::{self, Limit},
    nm::{
        ACTIVE, Error,
        error::{
            CallSnafu, DeactivatedSnafu, RollbackSnafu, SaveSnafu,
        },
        profile, proxy, root,
    },
};
use snafu::{IntoError, ResultExt};
use std::time::Duration;
use tokio::{sync::oneshot, time::sleep};
use zbus::{OwnedObjectPath, Proxy};

pub(super) struct Activation {
    pub active: OwnedObjectPath,
    pub created: Option<OwnedObjectPath>,
}

pub(super) struct Finish {
    pub activation: Activation,
    pub cancel: oneshot::Receiver<()>,
}

// NMActiveConnectionState
const ACTIVATED: u32 = 2;
const DEACTIVATING: u32 = 3;
const DEACTIVATED: u32 = 4;

const POLL: Duration = Duration::from_millis(250);
const ROLLBACK: Limit = Limit {
    step: "activation rollback",
    duration: Duration::from_secs(5),
};

pub(super) async fn finish(
    bus: &Bus,
    finish: Finish,
) -> Result<(), Error> {
    let Finish {
        activation,
        mut cancel,
    } = finish;
    let active = proxy(
        bus,
        Object {
            path: activation.active.as_str(),
            interface: ACTIVE,
        },
    )
    .await?;
    let attempt = flow::attended(&mut cancel, _wait(&active)).await;
    if let Err(error) = attempt {
        let rollback =
            flow::within(ROLLBACK, _rollback(bus, &activation));
        return Err(match rollback.await {
            Ok(()) => error,
            Err(rollback) => RollbackSnafu {
                rollback: Box::new(rollback),
            }
            .into_error(Box::new(error)),
        });
    }
    if let Some(created) = activation.created {
        profile::open(bus, created.as_str())
            .await?
            .call::<_, _, ()>("Save", &())
            .await
            .context(SaveSnafu)?;
    }
    Ok(())
}

async fn _wait(active: &Proxy<'_>) -> Result<(), Error> {
    loop {
        match bus::get::<u32>(active, "State").await? {
            ACTIVATED => return Ok(()),
            DEACTIVATING | DEACTIVATED => {
                return DeactivatedSnafu.fail();
            }
            _ => sleep(POLL).await,
        }
    }
}

async fn _rollback(
    bus: &Bus,
    activation: &Activation,
) -> Result<(), Error> {
    if let Some(created) = &activation.created {
        return profile::open(bus, created.as_str())
            .await?
            .call("Delete", &())
            .await
            .context(CallSnafu { method: "Delete" });
    }
    root(bus)
        .await?
        .call("DeactivateConnection", &(&activation.active,))
        .await
        .context(CallSnafu {
            method: "DeactivateConnection",
        })
}
