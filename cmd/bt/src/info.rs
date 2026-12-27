use crate::{
    bus::{Bus, Endpoint, Error},
    model::{Device, Objects, Properties, optional},
};
use std::{collections::HashMap, time::Duration};
use zbus::{OwnedObjectPath, OwnedVariant};

#[cfg(test)]
#[path = "../tests/unit/info.rs"]
mod tests;

const SERVICE: &str = "org.bluez.GattService1";
const CHARACTERISTIC: &str = "org.bluez.GattCharacteristic1";
const DEVICE_INFORMATION: &str =
    "0000180a-0000-1000-8000-00805f9b34fb";
const READ_WAIT: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Info {
    pub fields: Vec<Field>,
    pub unavailable: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub label: String,
    pub value: String,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Characteristic {
    label: &'static str,
    path: String,
}

// a characteristic that fails or times out is listed as unavailable
// instead of failing the whole read
pub async fn read(bus: &Bus, device: &Device) -> Result<Info, Error> {
    let objects = bus.objects().await?;
    let mut info = Info::default();
    if !device.connected {
        return Ok(info);
    }
    for Characteristic { label, path } in
        _characteristics(&objects, &device.target.path)
    {
        let value =
            tokio::time::timeout(READ_WAIT, _read_value(bus, &path))
                .await
                .ok()
                .flatten()
                .filter(|value| !value.is_empty());
        match value {
            Some(value) => info.fields.push(Field {
                label: label.into(),
                value,
            }),
            None => info.unavailable.push(label.into()),
        }
    }
    Ok(info)
}

async fn _read_value(bus: &Bus, path: &str) -> Option<String> {
    let proxy = bus
        .proxy(Endpoint {
            path,
            interface: CHARACTERISTIC,
        })
        .await
        .ok()?;
    let options = HashMap::<String, OwnedVariant>::new();
    let value: Vec<u8> =
        proxy.call("ReadValue", &(options,)).await.ok()?;
    Some(
        String::from_utf8_lossy(&value)
            .trim_matches(char::from(0))
            .trim()
            .to_owned(),
    )
}

fn _characteristics(
    objects: &Objects,
    device: &str,
) -> Vec<Characteristic> {
    let services: Vec<_> = objects
        .iter()
        .filter_map(|(path, interfaces)| {
            let properties = interfaces.get(SERVICE)?;
            (optional::<String>(properties, "UUID")?
                .eq_ignore_ascii_case(DEVICE_INFORMATION)
                && _path(properties, "Device")?.as_str() == device)
                .then_some(path)
        })
        .collect();
    let mut fields: Vec<_> = objects
        .iter()
        .filter_map(|(path, interfaces)| {
            let props = interfaces.get(CHARACTERISTIC)?;
            let service = _path(props, "Service")?;
            if !services.contains(&&service)
                || !optional::<Vec<String>>(props, "Flags")?
                    .iter()
                    .any(|flag| flag == "read")
            {
                return None;
            }
            Some(Characteristic {
                label: _label(&optional::<String>(props, "UUID")?)?,
                path: path.to_string(),
            })
        })
        .collect();
    fields.sort_unstable();
    fields
}

fn _path(
    properties: &Properties,
    name: &str,
) -> Option<OwnedObjectPath> {
    optional(properties, name)
}

fn _label(uuid: &str) -> Option<&'static str> {
    match uuid.to_ascii_lowercase().as_str() {
        "00002a29-0000-1000-8000-00805f9b34fb" => {
            Some("Manufacturer")
        }
        "00002a24-0000-1000-8000-00805f9b34fb" => Some("Model"),
        "00002a25-0000-1000-8000-00805f9b34fb" => Some("Serial"),
        "00002a26-0000-1000-8000-00805f9b34fb" => Some("Firmware"),
        "00002a27-0000-1000-8000-00805f9b34fb" => Some("Hardware"),
        "00002a28-0000-1000-8000-00805f9b34fb" => Some("Software"),
        _ => None,
    }
}
