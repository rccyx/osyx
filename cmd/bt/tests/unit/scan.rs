use super::Observed;
use crate::fixtures;

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn scan_keeps_seen_devices_without_inventing_offline_ones() -> Outcome
{
    let mut snapshot = fixtures::snapshot()?;
    let mut observed = Observed::new(&snapshot, fixtures::PRIMARY);
    observed.update(&snapshot);
    let device = snapshot
        .devices
        .iter_mut()
        .find(|d| d.target.path == fixtures::NEARBY)
        .ok_or("nearby keyboard")?;
    device.rssi = None;
    observed.update(&snapshot);
    let results = observed.finish();
    assert_eq!(results.len(), 1);
    let result = results.first().ok_or("scan result")?;
    assert_eq!(result.target.path, fixtures::NEARBY);
    assert_eq!(result.rssi, None);
    Ok(())
}
