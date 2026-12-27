use super::{Action, Sample, Stats, Unit};
use std::time::Duration;

#[test]
fn cpu_rate_is_per_logical_core() {
    let before = Stats {
        cpu_time: Some(1_000_000_000),
        ..Stats::default()
    };
    let mut now = Stats {
        cpu_time: Some(4_000_000_000),
        ..Stats::default()
    };
    now.sample(Sample {
        previous: &before,
        elapsed: Duration::from_secs(2),
    });
    assert_eq!(now.cpu(), "150.00%");
}

#[test]
fn counter_reset_does_not_fake_cpu_usage() {
    let before = Stats {
        cpu_time: Some(20),
        ..Stats::default()
    };
    let mut now = Stats {
        cpu_time: Some(1),
        ..Stats::default()
    };
    now.sample(Sample {
        previous: &before,
        elapsed: Duration::from_secs(2),
    });
    assert_eq!(now.cpu(), "-");
}

#[test]
fn inactive_disabled_unit_offers_start_and_enable() {
    let unit =
        Unit::installed("example.service".into(), "disabled".into());
    assert!(unit.actions().contains(&Action::Start));
    assert!(unit.actions().contains(&Action::Enable));
    assert!(!unit.actions().contains(&Action::Stop));
}
