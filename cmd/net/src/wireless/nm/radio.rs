use super::{ACTIVE, DEVICE, Error, WIFI, properties};
use crate::{
    model::{Device, Link, LinkState, Security},
    wireless::bus::{self, Bus, Object, Properties},
};

pub(super) struct Radio<'a> {
    _path: &'a str,
    _device: Properties,
    _wifi: Properties,
}

// NM80211ApFlags and NM80211ApSecurityFlags
const PRIVACY: u32 = 0x1;
pub(super) const KEY_PSK: u32 = 0x100;
const KEY_8021X: u32 = 0x200;
const KEY_SAE: u32 = 0x400;
const KEY_OWE: u32 = 0x800;
const KEY_OWE_TRANSITION: u32 = 0x1000;
const KEY_SUITE_B: u32 = 0x2000;

// NM80211Mode
const ADHOC: u32 = 1;
const INFRASTRUCTURE: u32 = 2;
const AP_MODE: u32 = 3;
const MESH: u32 = 4;

// NMDeviceState
const UNMANAGED: u32 = 10;
const UNAVAILABLE: u32 = 20;
const PREPARE: u32 = 40;
const ACTIVATED: u32 = 100;
const DEACTIVATING: u32 = 110;
const FAILED: u32 = 120;

pub(super) async fn radio<'a>(
    bus: &Bus,
    path: &'a str,
) -> Result<Radio<'a>, Error> {
    let device = properties(
        bus,
        Object {
            path,
            interface: DEVICE,
        },
    )
    .await?;
    let wifi = properties(
        bus,
        Object {
            path,
            interface: WIFI,
        },
    )
    .await?;
    Ok(Radio {
        _path: path,
        _device: device,
        _wifi: wifi,
    })
}

pub(super) fn security(
    properties: &Properties,
) -> Result<Security, Error> {
    let flags: u32 = bus::required(properties, "Flags")?;
    let wpa: u32 = bus::required(properties, "WpaFlags")?;
    let rsn: u32 = bus::required(properties, "RsnFlags")?;
    let keys = wpa | rsn;
    Ok(match keys {
        _ if keys & (KEY_PSK | KEY_SAE) != 0 => Security::Psk,
        _ if keys & (KEY_8021X | KEY_SUITE_B) != 0 => {
            Security::Enterprise
        }
        _ if keys & (KEY_OWE | KEY_OWE_TRANSITION) != 0 => {
            Security::Owe
        }
        _ if flags & PRIVACY == 0 => Security::Open,
        0 => Security::Wep,
        _ => Security::Unknown(format!("0x{keys:x}")),
    })
}

impl Radio<'_> {
    pub(super) fn device(
        &self,
        powered: bool,
    ) -> Result<Device, Error> {
        let mode: u32 = bus::required(&self._wifi, "Mode")?;
        let address = match bus::optional::<String>(
            &self._device,
            "HwAddress",
        )? {
            Some(address) => address,
            None => bus::required(&self._wifi, "HwAddress")?,
        };
        let name = match mode {
            ADHOC => "ad-hoc",
            AP_MODE => "ap",
            MESH => "mesh",
            _ => "station",
        };
        Ok(Device {
            path: self._path.to_owned(),
            name: bus::required(&self._device, "Interface")?,
            address: address.to_ascii_lowercase(),
            powered,
            mode: name.to_owned(),
            station: matches!(mode, 0 | INFRASTRUCTURE),
        })
    }

    pub(super) fn connected(&self) -> Result<bool, Error> {
        Ok(self._state()? == ACTIVATED)
    }

    pub(super) fn active_ap(&self) -> Result<Option<String>, Error> {
        Ok(bus::object_path(&self._wifi, "ActiveAccessPoint")?)
    }

    pub(super) fn access_points(&self) -> Result<Vec<String>, Error> {
        let paths: Vec<zbus::OwnedObjectPath> =
            bus::required(&self._wifi, "AccessPoints")?;
        Ok(paths
            .iter()
            .map(|path| path.as_str().to_owned())
            .collect())
    }

    pub(super) fn available(&self) -> Result<Vec<String>, Error> {
        let paths: Vec<zbus::OwnedObjectPath> =
            bus::required(&self._device, "AvailableConnections")?;
        Ok(paths
            .iter()
            .map(|path| path.as_str().to_owned())
            .collect())
    }

    pub(super) const fn path(&self) -> &str {
        self._path
    }

    pub(super) async fn profile_path(
        &self,
        bus: &Bus,
    ) -> Result<Option<String>, Error> {
        let active =
            bus::object_path(&self._device, "ActiveConnection")?;
        let Some(active) = active else {
            return Ok(None);
        };
        let properties = properties(
            bus,
            Object {
                path: &active,
                interface: ACTIVE,
            },
        )
        .await?;
        Ok(bus::object_path(&properties, "Connection")?)
    }

    pub(super) fn link(&self) -> Result<Link, Error> {
        let status = self._state()?;
        let state = match status {
            UNMANAGED | UNAVAILABLE => LinkState::Unavailable,
            PREPARE..ACTIVATED => LinkState::Connecting,
            ACTIVATED => LinkState::Connected,
            DEACTIVATING => LinkState::Disconnecting,
            FAILED => LinkState::Failed,
            _ => LinkState::Disconnected,
        };
        let mut link = Link::new(self._path.to_owned(), state);
        if status == ACTIVATED {
            link.connected = self.active_ap()?;
        }
        Ok(link)
    }

    fn _state(&self) -> Result<u32, Error> {
        Ok(bus::required(&self._device, "State")?)
    }
}
