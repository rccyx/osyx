use crate::kind::{Classification, Kind};
use error::{
    AdapterPathSnafu, AmbiguousSnafu, CopySnafu, InvalidSnafu,
    MissingSnafu, NoAdapterSnafu, UnknownAdapterSnafu,
    UnknownDeviceSnafu, VanishedSnafu,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::collections::HashMap;
use zbus::{OwnedObjectPath, OwnedVariant};

pub use error::Error;

mod error;
#[cfg(test)]
#[path = "../../tests/unit/model.rs"]
mod tests;

pub type Properties = HashMap<String, OwnedVariant>;
pub type Interfaces = HashMap<String, Properties>;
pub type Objects = HashMap<OwnedObjectPath, Interfaces>;

pub const ADAPTER: &str = "org.bluez.Adapter1";
pub const DEVICE: &str = "org.bluez.Device1";
const BATTERY: &str = "org.bluez.Battery1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adapter {
    pub path: String,
    pub name: String,
    pub address: String,
    pub powered: bool,
    pub discovering: bool,
    pub visibility: Visibility,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Visibility {
    pub discoverable: bool,
    pub pairable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub path: String,
    pub adapter: String,
    pub address: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub target: Target,
    pub name: String,
    pub kind: Kind,
    pub paired: bool,
    pub bonded: Option<bool>,
    pub connected: bool,
    pub security: Security,
    pub battery: Option<u8>,
    pub rssi: Option<i16>,
    pub icon: Option<String>,
    pub class: Option<u32>,
    pub appearance: Option<u16>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Security {
    pub trusted: bool,
    pub blocked: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub adapters: Vec<Adapter>,
    pub devices: Vec<Device>,
}

#[derive(Clone, Copy)]
pub struct DeviceSelector<'a> {
    pub adapter: &'a str,
    pub selector: &'a str,
}

impl Snapshot {
    pub fn parse(objects: &Objects) -> Result<Self, Error> {
        let adapters =
            objects.iter().filter_map(|(path, interfaces)| {
                let properties = interfaces.get(ADAPTER)?;
                Some(Adapter::parse(path.as_str(), properties))
            });
        let devices =
            objects.iter().filter_map(|(path, interfaces)| {
                let properties = interfaces.get(DEVICE)?;
                let device = Device::parse(path.as_str(), properties);
                Some(device.map(|device| device._charged(interfaces)))
            });
        let mut snapshot = Self {
            adapters: adapters.collect::<Result<_, _>>()?,
            devices: devices.collect::<Result<_, _>>()?,
        };
        snapshot.adapters.sort_by(|a, b| a.name.cmp(&b.name));
        snapshot.devices.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.target.path.cmp(&b.target.path))
        });
        Ok(snapshot)
    }

    pub fn adapter(
        &self,
        selector: Option<&str>,
    ) -> Result<&Adapter, Error> {
        let Some(selector) = selector else {
            return self
                .adapters
                .iter()
                .find(|a| a.powered)
                .or_else(|| self.adapters.first())
                .context(NoAdapterSnafu);
        };
        self.adapters
            .iter()
            .find(|a| {
                a.name == selector
                    || a.address.eq_ignore_ascii_case(selector)
            })
            .context(UnknownAdapterSnafu {
                selector: tui::escape_control(selector),
            })
    }

    pub fn device(
        &self,
        select: DeviceSelector<'_>,
    ) -> Result<&Device, Error> {
        let DeviceSelector { adapter, selector } = select;
        let mut matches = self.devices.iter().filter(|d| {
            d.target.adapter == adapter
                && (d.target.address.eq_ignore_ascii_case(selector)
                    || d.name.eq_ignore_ascii_case(selector))
        });
        let device = matches.next().context(UnknownDeviceSnafu {
            selector: tui::escape_control(selector),
        })?;
        ensure!(matches.next().is_none(), AmbiguousSnafu);
        Ok(device)
    }

    pub fn verify(&self, target: &Target) -> Result<&Device, Error> {
        self.devices
            .iter()
            .find(|d| d.target == *target)
            .context(VanishedSnafu)
    }
}

impl Adapter {
    fn parse(
        path: &str,
        properties: &Properties,
    ) -> Result<Self, Error> {
        Ok(Self {
            path: path.to_owned(),
            name: path
                .rsplit('/')
                .next()
                .context(AdapterPathSnafu { path })?
                .to_owned(),
            address: required(properties, "Address")?,
            powered: required(properties, "Powered")?,
            discovering: required(properties, "Discovering")?,
            visibility: Visibility {
                discoverable: required(properties, "Discoverable")?,
                pairable: required(properties, "Pairable")?,
            },
        })
    }
}

impl Device {
    fn parse(
        path: &str,
        properties: &Properties,
    ) -> Result<Self, Error> {
        let address: String = required(properties, "Address")?;
        let class = optional(properties, "Class");
        let appearance = optional(properties, "Appearance");
        let icon = optional::<String>(properties, "Icon");
        Ok(Self {
            target: Target {
                path: path.to_owned(),
                adapter: required::<OwnedObjectPath>(
                    properties, "Adapter",
                )?
                .to_string(),
                address: address.clone(),
            },
            name: optional::<String>(properties, "Alias")
                .filter(|name| !name.is_empty())
                .unwrap_or(address),
            kind: Kind::classify(Classification {
                class,
                appearance,
                icon: icon.as_deref(),
            }),
            paired: required(properties, "Paired")?,
            bonded: optional(properties, "Bonded"),
            connected: required(properties, "Connected")?,
            security: Security {
                trusted: required(properties, "Trusted")?,
                blocked: required(properties, "Blocked")?,
            },
            battery: None,
            rssi: optional(properties, "RSSI"),
            icon,
            class,
            appearance,
        })
    }

    // a battery level past 100 is a bogus report, so it's dropped
    fn _charged(mut self, interfaces: &Interfaces) -> Self {
        self.battery = interfaces
            .get(BATTERY)
            .and_then(|properties| {
                optional::<u8>(properties, "Percentage")
            })
            .filter(|percentage| *percentage <= 100);
        self
    }

    pub fn saved(&self) -> bool {
        self.bonded.unwrap_or(self.paired) || self.paired
    }

    pub const fn state(&self) -> &'static str {
        if self.security.blocked {
            "Blocked"
        } else if self.connected {
            "Connected"
        } else if self.paired {
            "Paired"
        } else {
            "Not paired"
        }
    }
}

pub fn optional<T: TryFrom<OwnedVariant>>(
    properties: &Properties,
    name: &str,
) -> Option<T> {
    properties
        .get(name)
        .and_then(|v| v.try_clone().ok())
        .and_then(|v| T::try_from(v).ok())
}

fn required<T>(
    properties: &Properties,
    name: &str,
) -> Result<T, Error>
where
    T: TryFrom<OwnedVariant>,
    T::Error: std::error::Error + Send + Sync + 'static,
{
    let value =
        properties.get(name).context(MissingSnafu { name })?;
    let copy = value.try_clone().context(CopySnafu { name })?;
    T::try_from(copy)
        .map_err(Box::from)
        .context(InvalidSnafu { name })
}
