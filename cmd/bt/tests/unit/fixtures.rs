use crate::model::{ADAPTER, DEVICE, Objects, Properties, Snapshot};
use std::collections::HashMap;
use zbus::{ObjectPath, OwnedObjectPath, OwnedVariant, Str};

type Outcome<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub const PRIMARY: &str = "/org/bluez/hci0";
pub const SECONDARY: &str = "/org/bluez/hci1";
pub const HEADPHONES: &str = "/org/bluez/hci0/dev_10_00_00_00_00_01";
pub const MOUSE: &str = "/org/bluez/hci0/dev_10_00_00_00_00_02";
pub const SAVED: &str = "/org/bluez/hci0/dev_10_00_00_00_00_03";
pub const NEARBY: &str = "/org/bluez/hci0/dev_10_00_00_00_00_04";
pub const OTHER: &str = "/org/bluez/hci1/dev_10_00_00_00_00_05";

#[derive(Clone, Copy)]
struct DeviceProperties<'a> {
    path: &'a str,
    adapter: &'a str,
    name: &'a str,
    address: &'a str,
    paired: bool,
    connected: bool,
    class: u32,
    battery: Option<u8>,
    rssi: Option<i16>,
}

const ADAPTERS: [AdapterProperties<'static>; 2] = [
    AdapterProperties {
        path: PRIMARY,
        address: "00:00:00:00:00:01",
        powered: true,
    },
    AdapterProperties {
        path: SECONDARY,
        address: "00:00:00:00:00:02",
        powered: false,
    },
];

const DEVICES: [DeviceProperties<'static>; 5] = [
    DeviceProperties {
        path: HEADPHONES,
        adapter: PRIMARY,
        name: "Headphones",
        address: "10:00:00:00:00:01",
        paired: true,
        connected: true,
        class: 0x0418,
        battery: Some(85),
        rssi: None,
    },
    DeviceProperties {
        path: MOUSE,
        adapter: PRIMARY,
        name: "Mouse",
        address: "10:00:00:00:00:02",
        paired: true,
        connected: true,
        class: 0x0580,
        battery: None,
        rssi: None,
    },
    DeviceProperties {
        path: SAVED,
        adapter: PRIMARY,
        name: "Keyboard",
        address: "10:00:00:00:00:03",
        paired: true,
        connected: false,
        class: 0x0540,
        battery: Some(101),
        rssi: None,
    },
    DeviceProperties {
        path: NEARBY,
        adapter: PRIMARY,
        name: "Keyboard",
        address: "10:00:00:00:00:04",
        paired: false,
        connected: false,
        class: 0x0540,
        battery: None,
        rssi: Some(-67),
    },
    DeviceProperties {
        path: OTHER,
        adapter: SECONDARY,
        name: "Headphones",
        address: "10:00:00:00:00:05",
        paired: true,
        connected: false,
        class: 0x0418,
        battery: None,
        rssi: None,
    },
];

#[derive(Clone, Copy)]
struct AdapterProperties<'a> {
    path: &'a str,
    address: &'a str,
    powered: bool,
}

pub fn objects() -> Outcome<Objects> {
    let mut objects = Objects::new();
    for adapter in ADAPTERS {
        let AdapterProperties {
            path,
            address,
            powered,
        } = adapter;
        let properties = HashMap::from([
            ("Address".into(), text(address)),
            ("Powered".into(), powered.into()),
            ("Discovering".into(), false.into()),
            ("Discoverable".into(), false.into()),
            ("Pairable".into(), true.into()),
        ]);
        objects.insert(
            OwnedObjectPath::try_from(path)?,
            HashMap::from([(ADAPTER.into(), properties)]),
        );
    }
    for device in DEVICES {
        insert(&mut objects, device)?;
    }
    Ok(objects)
}

pub fn snapshot() -> Outcome<Snapshot> {
    Ok(Snapshot::parse(&objects()?)?)
}

fn insert(
    objects: &mut Objects,
    device: DeviceProperties<'_>,
) -> Outcome {
    let mut properties = Properties::from([
        ("Address".into(), text(device.address)),
        ("Alias".into(), text(device.name)),
        (
            "Adapter".into(),
            OwnedVariant::from(ObjectPath::try_from(device.adapter)?),
        ),
        ("Paired".into(), device.paired.into()),
        ("Connected".into(), device.connected.into()),
        ("Trusted".into(), false.into()),
        ("Blocked".into(), false.into()),
        ("Class".into(), device.class.into()),
    ]);
    if let Some(rssi) = device.rssi {
        properties.insert("RSSI".into(), rssi.into());
    }
    let mut interfaces = HashMap::from([(DEVICE.into(), properties)]);
    if let Some(battery) = device.battery {
        interfaces.insert(
            "org.bluez.Battery1".into(),
            HashMap::from([("Percentage".into(), battery.into())]),
        );
    }
    objects
        .insert(OwnedObjectPath::try_from(device.path)?, interfaces);
    Ok(())
}

fn text(value: &str) -> OwnedVariant {
    OwnedVariant::from(Str::from(value))
}
