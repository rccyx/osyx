use super::{
    Error, Objects, Storage,
    error::{ConnectSnafu, ObjectsSnafu, ProxySnafu},
    parse,
};
use snafu::ResultExt;
use std::time::Duration;
use zbus::{
    Connection, Proxy,
    proxy::{Builder, CacheProperties},
};

#[derive(Clone)]
pub struct Bus {
    _connection: Connection,
}

pub(super) struct Endpoint<'a> {
    pub(super) path: &'a str,
    pub(super) interface: &'a str,
}

const DEST: &str = "org.freedesktop.UDisks2";
const ROOT: &str = "/org/freedesktop/UDisks2";

impl Bus {
    pub async fn open() -> Result<Self, Error> {
        let connection = zbus::connection::Builder::system()
            .method_timeout(Duration::from_mins(3))
            .build()
            .await
            .context(ConnectSnafu)?;
        Ok(Self {
            _connection: connection,
        })
    }

    pub async fn snapshot(&self) -> Result<Storage, Error> {
        parse::storage(&self._objects().await?)
    }

    pub(super) async fn proxy(
        &self,
        endpoint: Endpoint<'_>,
    ) -> Result<Proxy<'static>, Error> {
        let Endpoint { path, interface } = endpoint;
        Builder::new(&self._connection)
            .destination(DEST)
            .path(path.to_owned())
            .interface(interface.to_owned())
            .cache_properties(CacheProperties::No)
            .build()
            .await
            .context(ProxySnafu { object: path })
    }

    async fn _objects(&self) -> Result<Objects, Error> {
        self.proxy(Endpoint {
            path: ROOT,
            interface: "org.freedesktop.DBus.ObjectManager",
        })
        .await?
        .call("GetManagedObjects", &())
        .await
        .context(ObjectsSnafu)
    }
}
