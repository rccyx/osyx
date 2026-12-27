use super::{
    Execution,
    bus::{self, Bus, Endpoint, Object, Properties},
};
use crate::model::{Outcome, Snapshot};
use error::{
    CallSnafu, DaemonSnafu, EncodeSnafu, NameSnafu, OwnerSnafu,
    PathSnafu, PropertiesSnafu,
};
use snafu::ResultExt;
use zbus::{
    OwnedObjectPath, OwnedVariant, Proxy, Variant, fdo::DBusProxy,
    names::BusName,
};

pub use error::Error;

mod action;
mod error;
mod profile;
mod radio;
mod share;
mod snapshot;

const SERVICE: &str = "org.freedesktop.NetworkManager";
const ROOT: &str = "/org/freedesktop/NetworkManager";
const DEVICE: &str = "org.freedesktop.NetworkManager.Device";
const WIFI: &str = "org.freedesktop.NetworkManager.Device.Wireless";
const AP: &str = "org.freedesktop.NetworkManager.AccessPoint";
const ACTIVE: &str =
    "org.freedesktop.NetworkManager.Connection.Active";
const PROFILE: &str =
    "org.freedesktop.NetworkManager.Settings.Connection";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const WIFI_TYPE: u32 = 2;

pub(super) async fn owns_wifi(bus: &Bus) -> Result<bool, Error> {
    let dbus =
        DBusProxy::new(&bus.connection).await.context(DaemonSnafu)?;
    let name = BusName::try_from(SERVICE)
        .context(NameSnafu { name: SERVICE })?;
    let owned =
        dbus.name_has_owner(name).await.context(OwnerSnafu)?;
    if !owned {
        return Ok(false);
    }
    Ok(!devices(bus).await?.is_empty())
}

pub(super) async fn read(bus: &Bus) -> Result<Snapshot, Error> {
    snapshot::read(bus).await
}

pub(super) async fn execute(
    bus: &Bus,
    execution: Execution,
) -> Result<Outcome, Error> {
    action::execute(bus, execution).await
}

async fn proxy(
    bus: &Bus,
    object: Object<'_>,
) -> Result<Proxy<'static>, Error> {
    Ok(bus
        .proxy_to(Endpoint {
            service: SERVICE,
            object,
        })
        .await?)
}

async fn properties(
    bus: &Bus,
    object: Object<'_>,
) -> Result<Properties, Error> {
    let proxy = proxy(
        bus,
        Object {
            path: object.path,
            interface: PROPERTIES,
        },
    )
    .await?;
    proxy.call("GetAll", &(object.interface,)).await.context(
        PropertiesSnafu {
            interface: object.interface,
            path: object.path,
        },
    )
}

async fn root(bus: &Bus) -> Result<Proxy<'static>, Error> {
    proxy(
        bus,
        Object {
            path: ROOT,
            interface: SERVICE,
        },
    )
    .await
}

async fn devices(bus: &Bus) -> Result<Vec<OwnedObjectPath>, Error> {
    let paths: Vec<OwnedObjectPath> =
        root(bus).await?.call("GetDevices", &()).await.context(
            CallSnafu {
                method: "GetDevices",
            },
        )?;
    let mut wifi = Vec::new();
    for path in paths {
        if _managed_wifi(bus, path.as_str()).await? {
            wifi.push(path);
        }
    }
    Ok(wifi)
}

fn path(value: &str) -> Result<OwnedObjectPath, Error> {
    OwnedObjectPath::try_from(value)
        .context(PathSnafu { path: value })
}

fn variant<'a>(
    value: impl Into<Variant<'a>>,
) -> Result<OwnedVariant, Error> {
    OwnedVariant::try_from(value.into()).context(EncodeSnafu)
}

async fn _managed_wifi(bus: &Bus, path: &str) -> Result<bool, Error> {
    let device = proxy(
        bus,
        Object {
            path,
            interface: DEVICE,
        },
    )
    .await?;
    let kind: u32 = bus::get(&device, "DeviceType").await?;
    let managed: bool = bus::get(&device, "Managed").await?;
    Ok(kind == WIFI_TYPE && managed)
}
