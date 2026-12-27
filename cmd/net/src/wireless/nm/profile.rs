use super::{
    Error, PROFILE,
    error::{
        CallSnafu, NoConnectionSettingsSnafu, ProfileChangedSnafu,
        ProfileGoneSnafu,
    },
    proxy,
};
use crate::{
    model::{Known, Security},
    wireless::bus::{self, Bus, Object, Properties},
};
use snafu::{OptionExt, ResultExt, ensure};
use std::collections::HashMap;
use zbus::{OwnedObjectPath, Proxy};

pub(super) type Settings = HashMap<String, Properties>;

pub(super) struct Checked {
    pub connection: Proxy<'static>,
    pub profile: Known,
}

const SETTINGS: &str = "org.freedesktop.NetworkManager.Settings";
const SETTINGS_PATH: &str =
    "/org/freedesktop/NetworkManager/Settings";
pub(super) const WIRELESS: &str = "802-11-wireless";
pub(super) const SECURITY: &str = "802-11-wireless-security";

pub(super) async fn list(bus: &Bus) -> Result<Vec<Known>, Error> {
    let settings = proxy(
        bus,
        Object {
            path: SETTINGS_PATH,
            interface: SETTINGS,
        },
    )
    .await?;
    let paths: Vec<OwnedObjectPath> = settings
        .call("ListConnections", &())
        .await
        .context(CallSnafu {
            method: "ListConnections",
        })?;
    let mut known = Vec::new();
    for path in paths {
        let connection = open(bus, path.as_str()).await?;
        let settings = _settings(&connection).await?;
        let Some(profile) = _decode(path.as_str(), &settings)? else {
            continue;
        };
        if !bus::get::<bool>(&connection, "Unsaved").await? {
            known.push(profile);
        }
    }
    Ok(known)
}

pub(super) async fn open(
    bus: &Bus,
    path: &str,
) -> Result<Proxy<'static>, Error> {
    proxy(
        bus,
        Object {
            path,
            interface: PROFILE,
        },
    )
    .await
}

pub(super) async fn checked(
    bus: &Bus,
    reviewed: &Known,
) -> Result<Checked, Error> {
    let connection = open(bus, &reviewed.path).await?;
    let settings = _settings(&connection).await?;
    let profile = _decode(&reviewed.path, &settings)?
        .context(ProfileGoneSnafu)?;
    ensure!(
        profile.name == reviewed.name
            && profile.security == reviewed.security,
        ProfileChangedSnafu
    );
    Ok(Checked {
        connection,
        profile,
    })
}

pub(super) fn ssid_name(ssid: &[u8]) -> String {
    String::from_utf8_lossy(ssid).into_owned()
}

async fn _settings(
    connection: &Proxy<'_>,
) -> Result<Settings, Error> {
    connection
        .call("GetSettings", &())
        .await
        .context(CallSnafu {
            method: "GetSettings",
        })
}

fn _decode(
    path: &str,
    settings: &Settings,
) -> Result<Option<Known>, Error> {
    let Some(wifi) = settings.get(WIRELESS) else {
        return Ok(None);
    };
    let mode: Option<String> = bus::optional(wifi, "mode")?;
    if mode.is_some_and(|mode| mode != "infrastructure") {
        return Ok(None);
    }
    let ssid: Vec<u8> = bus::required(wifi, "ssid")?;
    let connection = settings
        .get("connection")
        .context(NoConnectionSettingsSnafu)?;
    let keys: Option<String> = match settings.get(SECURITY) {
        Some(security) => bus::optional(security, "key-mgmt")?,
        None => None,
    };
    Ok(Some(Known {
        path: path.to_owned(),
        name: ssid_name(&ssid),
        security: _security(keys.as_deref()),
        hidden: bus::optional(wifi, "hidden")?.unwrap_or(false),
        autoconnect: bus::optional(connection, "autoconnect")?
            .unwrap_or(true),
        last_connected: None,
    }))
}

fn _security(keys: Option<&str>) -> Security {
    match keys {
        None => Security::Open,
        Some("wpa-psk" | "sae") => Security::Psk,
        Some("wpa-eap" | "wpa-eap-suite-b-192" | "ieee8021x") => {
            Security::Enterprise
        }
        Some("none") => Security::Wep,
        Some("owe") => Security::Owe,
        Some(other) => Security::Unknown(other.to_owned()),
    }
}
