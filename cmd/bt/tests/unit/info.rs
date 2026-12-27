use super::{
    _characteristics, CHARACTERISTIC, Characteristic,
    DEVICE_INFORMATION, SERVICE,
};
use crate::{fixtures, model::Objects};
use std::collections::HashMap;
use zbus::{ObjectPath, OwnedObjectPath, OwnedVariant, Str, Variant};

type Outcome = Result<(), Box<dyn std::error::Error>>;

const MANUFACTURER: &str = "00002a29-0000-1000-8000-00805f9b34fb";
const MODEL: &str = "00002a24-0000-1000-8000-00805f9b34fb";

#[derive(Clone, Copy)]
struct Service<'a> {
    path: &'a str,
    device: &'a str,
}

#[derive(Clone, Copy)]
struct Gatt<'a> {
    parent: &'a str,
    suffix: &'a str,
    flag: &'a str,
    uuid: &'a str,
}

#[test]
fn only_readable_information_for_selected_device_is_returned()
-> Outcome {
    let service = "/org/bluez/hci0/dev_10_00_00_00_00_01/service0001";
    let second = "/org/bluez/hci0/dev_10_00_00_00_00_02/service0001";
    let mut objects = Objects::new();
    for entry in [
        Service {
            path: service,
            device: fixtures::HEADPHONES,
        },
        Service {
            path: second,
            device: fixtures::MOUSE,
        },
    ] {
        insert_service(&mut objects, entry)?;
    }
    for entry in [
        Gatt {
            parent: service,
            suffix: "char0002",
            flag: "read",
            uuid: MANUFACTURER,
        },
        Gatt {
            parent: service,
            suffix: "char0003",
            flag: "write",
            uuid: MODEL,
        },
        Gatt {
            parent: second,
            suffix: "char0002",
            flag: "read",
            uuid: MANUFACTURER,
        },
    ] {
        insert_characteristic(&mut objects, entry)?;
    }
    assert_eq!(
        _characteristics(&objects, fixtures::HEADPHONES),
        vec![Characteristic {
            label: "Manufacturer",
            path: format!("{service}/char0002"),
        }]
    );
    Ok(())
}

fn insert_service(
    objects: &mut Objects,
    service: Service<'_>,
) -> Outcome {
    let properties = HashMap::from([
        (
            "UUID".into(),
            OwnedVariant::from(Str::from(DEVICE_INFORMATION)),
        ),
        (
            "Device".into(),
            OwnedVariant::from(ObjectPath::try_from(service.device)?),
        ),
    ]);
    objects.insert(
        OwnedObjectPath::try_from(service.path)?,
        HashMap::from([(SERVICE.into(), properties)]),
    );
    Ok(())
}

fn insert_characteristic(
    objects: &mut Objects,
    gatt: Gatt<'_>,
) -> Outcome {
    let Gatt {
        parent,
        suffix,
        flag,
        uuid,
    } = gatt;
    let properties = HashMap::from([
        ("UUID".into(), OwnedVariant::from(Str::from(uuid))),
        (
            "Service".into(),
            OwnedVariant::from(ObjectPath::try_from(parent)?),
        ),
        (
            "Flags".into(),
            OwnedVariant::try_from(Variant::from(vec![flag]))?,
        ),
    ]);
    objects.insert(
        OwnedObjectPath::try_from(format!("{parent}/{suffix}"))?,
        HashMap::from([(CHARACTERISTIC.into(), properties)]),
    );
    Ok(())
}
