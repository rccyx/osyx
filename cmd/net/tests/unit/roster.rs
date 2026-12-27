use super::{CAPACITY, Clock, GRACE, RECENT, trim};
use std::collections::BTreeMap;

const BASELINE: u64 = 1_000_000;

#[test]
fn devices_from_the_first_sweep_are_never_new() {
    let clock = Clock {
        baseline: BASELINE,
        now: BASELINE + GRACE * 2,
    };
    assert!(!clock.fresh(BASELINE));
    assert!(!clock.fresh(BASELINE + GRACE));
    assert!(clock.fresh(BASELINE + GRACE + 1));
}

#[test]
fn a_device_stops_being_new_after_a_day() {
    let first = BASELINE + GRACE + 60;
    let later = Clock {
        baseline: BASELINE,
        now: first + RECENT,
    };
    assert!(!later.fresh(first));
    let sooner = Clock {
        baseline: BASELINE,
        now: first + RECENT - 1,
    };
    assert!(sooner.fresh(first));
}

#[test]
fn a_full_history_drops_the_oldest_devices() {
    let mut devices: BTreeMap<String, u64> = (0..CAPACITY + 2)
        .zip(0_u64..)
        .map(|(index, seen)| (format!("{index:012x}"), seen))
        .collect();
    trim(&mut devices);
    assert_eq!(devices.len(), CAPACITY);
    assert!(!devices.contains_key(&format!("{:012x}", 0)));
    assert!(!devices.contains_key(&format!("{:012x}", 1)));
    assert!(devices.contains_key(&format!("{:012x}", 2)));
}
