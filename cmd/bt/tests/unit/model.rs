use super::{DEVICE, DeviceSelector, Snapshot};
use crate::{fixtures, kind::Kind};
use zbus::OwnedObjectPath;

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn multiple_connected_devices_and_offline_saved_devices() -> Outcome {
    let snapshot = fixtures::snapshot()?;
    let adapter = snapshot.adapter(None)?;
    assert_eq!(adapter.path, fixtures::PRIMARY);
    assert_eq!(
        snapshot.adapter(Some("hci1"))?.path,
        fixtures::SECONDARY
    );
    assert_eq!(
        snapshot.devices.iter().filter(|d| d.connected).count(),
        2
    );
    let saved = snapshot
        .devices
        .iter()
        .find(|d| d.target.path == fixtures::SAVED)
        .ok_or("saved keyboard")?;
    assert!(saved.saved());
    assert!(!saved.connected);
    assert_eq!(saved.battery, None);
    let headphones = snapshot.device(DeviceSelector {
        adapter: fixtures::PRIMARY,
        selector: "headphones",
    })?;
    assert_eq!(headphones.kind, Kind::Headphones);
    assert_eq!(headphones.battery, Some(85));
    assert_eq!(headphones.bonded, None);
    Ok(())
}

#[test]
fn duplicate_names_require_address_and_target_is_revalidated()
-> Outcome {
    let mut snapshot = fixtures::snapshot()?;
    assert!(
        snapshot
            .device(DeviceSelector {
                adapter: fixtures::PRIMARY,
                selector: "Keyboard"
            })
            .is_err()
    );
    let device = snapshot.device(DeviceSelector {
        adapter: fixtures::PRIMARY,
        selector: "10:00:00:00:00:04",
    })?;
    let target = device.target.clone();
    assert_eq!(target.path, fixtures::NEARBY);
    snapshot.devices.retain(|d| d.target != target);
    assert!(snapshot.verify(&target).is_err());
    assert!(
        snapshot
            .device(DeviceSelector {
                adapter: fixtures::SECONDARY,
                selector: "10:00:00:00:00:04"
            })
            .is_err()
    );
    Ok(())
}

#[test]
fn invalid_required_properties_do_not_turn_into_false_state()
-> Outcome {
    let mut objects = fixtures::objects()?;
    let path = OwnedObjectPath::try_from(fixtures::HEADPHONES)?;
    let device = objects
        .get_mut(&path)
        .and_then(|interfaces| interfaces.get_mut(DEVICE))
        .ok_or("device fixture")?;
    device.insert("Connected".into(), 1_u8.into());
    assert!(Snapshot::parse(&objects).is_err());
    Ok(())
}
