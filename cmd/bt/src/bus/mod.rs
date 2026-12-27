use crate::model::{Objects, Snapshot};
use error::{
    BluezSnafu, ConnectSnafu, DaemonSnafu, ObjectsSnafu, ProxySnafu,
    TimeoutSnafu,
};
use snafu::ResultExt;
use std::time::Duration;
use zbus::{
    Connection, Proxy,
    proxy::{Builder, CacheProperties},
};

pub use error::Error;

mod error;

const METHOD_WAIT: Duration = Duration::from_secs(100);
const SNAPSHOT_WAIT: Duration = Duration::from_secs(8);

#[derive(Clone)]
pub struct Bus {
    pub connection: Connection,
    pub owner: String,
}

pub struct Endpoint<'a> {
    pub path: &'a str,
    pub interface: &'static str,
}

impl Bus {
    pub async fn open() -> Result<Self, Error> {
        let connection = zbus::connection::Builder::system()
            .method_timeout(METHOD_WAIT)
            .build()
            .await
            .context(ConnectSnafu)?;
        let proxy = Proxy::new(
            &connection,
            "org.freedesktop.DBus",
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
        )
        .await
        .context(DaemonSnafu)?;
        let owner = proxy
            .call("GetNameOwner", &("org.bluez",))
            .await
            .context(BluezSnafu)?;
        Ok(Self { connection, owner })
    }

    pub async fn proxy(
        &self,
        endpoint: Endpoint<'_>,
    ) -> Result<Proxy<'static>, Error> {
        Builder::new(&self.connection)
            .destination(self.owner.clone())
            .path(endpoint.path.to_owned())
            .interface(endpoint.interface)
            .cache_properties(CacheProperties::No)
            .build()
            .await
            .context(ProxySnafu {
                interface: endpoint.interface,
                path: endpoint.path,
            })
    }

    pub async fn objects(&self) -> Result<Objects, Error> {
        self.proxy(Endpoint {
            path: "/",
            interface: "org.freedesktop.DBus.ObjectManager",
        })
        .await?
        .call("GetManagedObjects", &())
        .await
        .context(ObjectsSnafu)
    }

    pub async fn snapshot(&self) -> Result<Snapshot, Error> {
        let objects =
            tokio::time::timeout(SNAPSHOT_WAIT, self.objects())
                .await
                .context(TimeoutSnafu)??;
        Ok(Snapshot::parse(&objects)?)
    }
}
