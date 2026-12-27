use crate::model::{Action, Detail, Properties, Scope, Unit};
use error::{
    ChangeSnafu, ConnectSnafu, DisconnectedSnafu, FailedSnafu,
    JobSnafu, NoJobSnafu, PendingSnafu, PropertiesSnafu, ProxySnafu,
    ReloadSnafu, SignalSnafu, SubscribeSnafu, UnavailableSnafu,
    WatchSnafu,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{future::poll_fn, pin::Pin, time::Duration};
use zbus::{
    Connection, OwnedObjectPath, Proxy,
    export::futures_core::Stream,
    proxy::{Builder, CacheProperties, MethodFlags, SignalStream},
};

pub use error::Error;

mod detail;
mod error;
mod units;

#[derive(Clone)]
pub struct Bus {
    _connection: Connection,
}

pub struct Endpoint<'a> {
    pub path: &'a str,
    pub interface: &'a str,
}

#[derive(Clone, Copy)]
pub struct Request<'a> {
    pub name: &'a str,
    pub action: Action,
}

#[derive(Clone, Copy)]
enum Job {
    Start,
    Stop,
    Restart,
    Reload,
}

#[derive(Clone, Copy)]
struct Run<'a> {
    name: &'a str,
    job: Job,
}

// these tuples are systemd wire signatures, not application records
type FileChanges = Vec<(String, String, String)>;
type EnableReply = (bool, FileChanges);
type JobRemoved = (u32, OwnedObjectPath, String, String);

const DEST: &str = "org.freedesktop.systemd1";
const PATH: &str = "/org/freedesktop/systemd1";
const MANAGER: &str = "org.freedesktop.systemd1.Manager";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const AUTH: MethodFlags = MethodFlags::ALLOW_INTERACTIVE_AUTH;
const JOB_TIMEOUT: Duration = Duration::from_mins(2);

impl Bus {
    pub async fn open(scope: Scope) -> Result<Self, Error> {
        let builder = match scope {
            Scope::System => zbus::connection::Builder::system(),
            Scope::User => zbus::connection::Builder::session(),
        };
        let connection = builder
            .method_timeout(JOB_TIMEOUT)
            .build()
            .await
            .context(ConnectSnafu {
                scope: scope.label().to_lowercase(),
            })?;
        let bus = Self {
            _connection: connection,
        };
        let _version: String = bus
            .manager()
            .await?
            .get_property("Version")
            .await
            .context(UnavailableSnafu)?;
        Ok(bus)
    }

    pub async fn proxy(
        &self,
        endpoint: Endpoint<'_>,
    ) -> Result<Proxy<'static>, Error> {
        Builder::new(&self._connection)
            .destination(DEST)
            .path(endpoint.path.to_owned())
            .interface(endpoint.interface.to_owned())
            .cache_properties(CacheProperties::No)
            .build()
            .await
            .context(ProxySnafu)
    }

    pub async fn manager(&self) -> Result<Proxy<'static>, Error> {
        self.proxy(Endpoint {
            path: PATH,
            interface: MANAGER,
        })
        .await
    }

    pub async fn properties(
        &self,
        endpoint: Endpoint<'_>,
    ) -> Result<Properties, Error> {
        self.proxy(Endpoint {
            path: endpoint.path,
            interface: PROPERTIES,
        })
        .await?
        .call("GetAll", &(endpoint.interface,))
        .await
        .context(PropertiesSnafu {
            interface: endpoint.interface,
        })
    }

    pub async fn units(&self) -> Result<Vec<Unit>, Error> {
        units::list(self).await
    }

    pub async fn detail(&self, unit: &Unit) -> Result<Detail, Error> {
        detail::read(self, unit).await
    }

    pub async fn reload(&self) -> Result<(), Error> {
        _reload(&self.manager().await?).await
    }

    pub async fn operate(
        &self,
        request: Request<'_>,
    ) -> Result<(), Error> {
        let manager = self.manager().await?;
        let name = request.name;
        let job = match request.action {
            Action::Start | Action::EnableNow => Job::Start,
            Action::Stop | Action::DisableNow => Job::Stop,
            Action::Restart => Job::Restart,
            Action::Reload => Job::Reload,
            Action::Enable => return _enable(&manager, name).await,
            Action::Disable => return _disable(&manager, name).await,
            Action::Mask => return _mask(&manager, name).await,
            Action::Unmask => return _unmask(&manager, name).await,
            Action::ResetFailed => {
                return _reset(&manager, name).await;
            }
        };
        if request.action == Action::EnableNow {
            _enable(&manager, name).await?;
        }
        if request.action == Action::DisableNow {
            _disable(&manager, name).await?;
        }
        _job(&manager, Run { name, job }).await
    }
}

impl Job {
    const fn method(self) -> &'static str {
        match self {
            Self::Start => "StartUnit",
            Self::Stop => "StopUnit",
            Self::Restart => "RestartUnit",
            Self::Reload => "ReloadUnit",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Start => "Start",
            Self::Stop => "Stop",
            Self::Restart => "Restart",
            Self::Reload => "Reload",
        }
    }
}

async fn _reload(manager: &Proxy<'_>) -> Result<(), Error> {
    let _reply: Option<()> = manager
        .call_with_flags("Reload", AUTH, &())
        .await
        .context(ReloadSnafu)?;
    Ok(())
}

async fn _reset(
    manager: &Proxy<'_>,
    name: &str,
) -> Result<(), Error> {
    let _reply: Option<()> = manager
        .call_with_flags("ResetFailedUnit", AUTH, &(name,))
        .await
        .context(ChangeSnafu {
            verb: "reset the failed state of",
            name,
        })?;
    Ok(())
}

async fn _enable(
    manager: &Proxy<'_>,
    name: &str,
) -> Result<(), Error> {
    let _reply: Option<EnableReply> = manager
        .call_with_flags(
            "EnableUnitFiles",
            AUTH,
            &(vec![name], false, false),
        )
        .await
        .context(ChangeSnafu {
            verb: "enable",
            name,
        })?;
    _reload(manager).await
}

async fn _disable(
    manager: &Proxy<'_>,
    name: &str,
) -> Result<(), Error> {
    let _reply: Option<FileChanges> = manager
        .call_with_flags(
            "DisableUnitFiles",
            AUTH,
            &(vec![name], false),
        )
        .await
        .context(ChangeSnafu {
            verb: "disable",
            name,
        })?;
    _reload(manager).await
}

async fn _mask(manager: &Proxy<'_>, name: &str) -> Result<(), Error> {
    let _reply: Option<FileChanges> = manager
        .call_with_flags(
            "MaskUnitFiles",
            AUTH,
            &(vec![name], false, false),
        )
        .await
        .context(ChangeSnafu { verb: "mask", name })?;
    _reload(manager).await
}

async fn _unmask(
    manager: &Proxy<'_>,
    name: &str,
) -> Result<(), Error> {
    let _reply: Option<FileChanges> = manager
        .call_with_flags(
            "UnmaskUnitFiles",
            AUTH,
            &(vec![name], false),
        )
        .await
        .context(ChangeSnafu {
            verb: "unmask",
            name,
        })?;
    _reload(manager).await
}

async fn _job(
    manager: &Proxy<'_>,
    run: Run<'_>,
) -> Result<(), Error> {
    let Run { name, job } = run;
    // watch before starting so a fast job can't finish unseen
    let mut signals = manager
        .receive_signal("JobRemoved")
        .await
        .context(WatchSnafu)?;
    let _reply: () = manager
        .call("Subscribe", &())
        .await
        .context(SubscribeSnafu)?;
    let path: OwnedObjectPath = manager
        .call_with_flags(job.method(), AUTH, &(name, "fail"))
        .await
        .context(JobSnafu {
            label: job.label(),
            name,
        })?
        .context(NoJobSnafu { name })?;
    let outcome = tokio::time::timeout(
        JOB_TIMEOUT,
        _removed(&mut signals, &path),
    )
    .await
    .context(PendingSnafu)??;
    ensure!(outcome == "done", FailedSnafu { name, outcome });
    Ok(())
}

async fn _removed(
    signals: &mut SignalStream<'_>,
    job: &OwnedObjectPath,
) -> Result<String, Error> {
    while let Some(signal) =
        poll_fn(|cx| Pin::new(&mut *signals).poll_next(cx)).await
    {
        let (_, path, _, outcome): JobRemoved =
            signal.body().deserialize().context(SignalSnafu)?;
        if path == *job {
            return Ok(outcome);
        }
    }
    DisconnectedSnafu.fail()
}
