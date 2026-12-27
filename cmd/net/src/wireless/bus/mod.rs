use error::{
    ConnectSnafu, GetSnafu, InfoSnafu, InvalidSnafu, MissingSnafu,
    NotIntegerSnafu, ObjectsSnafu, ProxySnafu, RangeSnafu,
    RelativeStateSnafu,
};
use serde::de::DeserializeOwned;
use snafu::{OptionExt, ResultExt, ensure};
use std::{collections::HashMap, path::PathBuf};
use zbus::{
    Connection, OwnedObjectPath, OwnedVariant, Proxy, Type, Variant,
    proxy::{Builder, CacheProperties},
};

pub use error::Error;

mod error;

pub(super) type Properties = HashMap<String, OwnedVariant>;
pub(super) type Interfaces = HashMap<String, Properties>;
pub(super) type Objects = HashMap<OwnedObjectPath, Interfaces>;

pub(super) struct Bus {
    pub connection: Connection,
}

#[derive(Clone, Copy)]
pub(super) struct Object<'a> {
    pub path: &'a str,
    pub interface: &'static str,
}

pub(super) struct Endpoint<'a> {
    pub service: &'static str,
    pub object: Object<'a>,
}

pub(super) const SERVICE: &str = "net.connman.iwd";
pub(super) const DEVICE: &str = "net.connman.iwd.Device";
pub(super) const STATION: &str = "net.connman.iwd.Station";
pub(super) const DIAGNOSTIC: &str =
    "net.connman.iwd.StationDiagnostic";
pub(super) const NETWORK: &str = "net.connman.iwd.Network";
pub(super) const KNOWN: &str = "net.connman.iwd.KnownNetwork";
const MANAGER: &str = "org.freedesktop.DBus.ObjectManager";
const DAEMON: &str = "net.connman.iwd.Daemon";
const DAEMON_PATH: &str = "/net/connman/iwd";

impl Bus {
    pub async fn open() -> Result<Self, Error> {
        Ok(Self {
            connection: Connection::system()
                .await
                .context(ConnectSnafu)?,
        })
    }

    pub async fn proxy(
        &self,
        object: Object<'_>,
    ) -> Result<Proxy<'static>, Error> {
        self.proxy_to(Endpoint {
            service: SERVICE,
            object,
        })
        .await
    }

    pub async fn proxy_to(
        &self,
        endpoint: Endpoint<'_>,
    ) -> Result<Proxy<'static>, Error> {
        let Endpoint { service, object } = endpoint;
        Builder::new(&self.connection)
            .destination(service)
            .path(object.path.to_owned())
            .interface(object.interface)
            .cache_properties(CacheProperties::No)
            .build()
            .await
            .context(ProxySnafu {
                interface: object.interface,
                path: object.path,
            })
    }

    pub async fn objects(&self) -> Result<Objects, Error> {
        let proxy = self
            .proxy(Object {
                path: "/",
                interface: MANAGER,
            })
            .await?;
        proxy
            .call("GetManagedObjects", &())
            .await
            .context(ObjectsSnafu)
    }

    pub async fn state_directory(&self) -> Result<PathBuf, Error> {
        let daemon = self
            .proxy(Object {
                path: DAEMON_PATH,
                interface: DAEMON,
            })
            .await?;
        let info: Properties =
            daemon.call("GetInfo", &()).await.context(InfoSnafu)?;
        let path = PathBuf::from(required::<String>(
            &info,
            "StateDirectory",
        )?);
        ensure!(path.is_absolute(), RelativeStateSnafu { path });
        Ok(path)
    }
}

pub(super) async fn get<T>(
    proxy: &Proxy<'_>,
    name: &'static str,
) -> Result<T, Error>
where
    T: DeserializeOwned + Type,
{
    proxy.get_property(name).await.context(GetSnafu {
        name,
        interface: proxy.interface().to_string(),
    })
}

pub(super) fn optional<T>(
    properties: &Properties,
    name: &str,
) -> Result<Option<T>, Error>
where
    T: TryFrom<OwnedVariant, Error = zbus::Error>,
{
    let Some(value) = properties.get(name) else {
        return Ok(None);
    };
    let value = value.try_clone().context(InvalidSnafu { name })?;
    T::try_from(value).context(InvalidSnafu { name }).map(Some)
}

pub(super) fn required<T>(
    properties: &Properties,
    name: &str,
) -> Result<T, Error>
where
    T: TryFrom<OwnedVariant, Error = zbus::Error>,
{
    optional(properties, name)?.context(MissingSnafu { name })
}

// daemons don't agree on integer widths across versions, so any integer
// is accepted as long as it fits the field
pub(super) fn integer<T>(
    properties: &Properties,
    name: &str,
) -> Result<Option<T>, Error>
where
    T: TryFrom<i128>,
{
    let Some(value) = properties.get(name) else {
        return Ok(None);
    };
    let wide = _widen(value).context(NotIntegerSnafu { name })?;
    let fitted = T::try_from(wide).map_err(|_overflow| {
        RangeSnafu { name, value: wide }.build()
    })?;
    Ok(Some(fitted))
}

pub(super) fn object_path(
    properties: &Properties,
    name: &str,
) -> Result<Option<String>, Error> {
    let path = optional::<OwnedObjectPath>(properties, name)?;
    Ok(path
        .map(|path| path.as_str().to_owned())
        .filter(|path| path != "/"))
}

fn _widen(value: &Variant<'_>) -> Option<i128> {
    match value {
        Variant::U8(number) => Some(i128::from(*number)),
        Variant::I16(number) => Some(i128::from(*number)),
        Variant::U16(number) => Some(i128::from(*number)),
        Variant::I32(number) => Some(i128::from(*number)),
        Variant::U32(number) => Some(i128::from(*number)),
        Variant::I64(number) => Some(i128::from(*number)),
        Variant::U64(number) => Some(i128::from(*number)),
        Variant::Variant(inner) => _widen(inner),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/bus.rs"]
mod tests;
