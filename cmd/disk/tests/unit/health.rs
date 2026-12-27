use super::{Status, parse};
use crate::health::Error;

type Outcome = Result<(), Box<dyn std::error::Error>>;

const FAILING: &[u8] = br#"{
    "smart_status": {"passed": false},
    "temperature": {"current": 47},
    "nvme_smart_health_information_log": {
        "percentage_used": 12,
        "media_errors": 9
    }
}"#;

const DENIED: &[u8] =
    br#"{"smartctl":{"messages":[{"string":"Permission denied"}]}}"#;

#[test]
fn failing_smart_exit_still_exposes_drive_readings() -> Outcome {
    let report = parse(FAILING, 8)?;
    assert_eq!(report.status, Status::Failed);
    for (label, value) in [
        ("Temperature", "47 °C"),
        ("Endurance used", "12%"),
        ("Media errors", "9"),
    ] {
        let found = report.readings.iter().any(|reading| {
            reading.label == label && reading.value == value
        });
        assert!(found, "missing {label}");
    }
    Ok(())
}

#[test]
fn missing_health_is_unknown() -> Outcome {
    assert_eq!(parse(b"{}", 0)?.status, Status::Unknown);
    Ok(())
}

#[test]
fn unopenable_drive_is_its_own_variant() {
    let result = parse(DENIED, 2);
    assert!(matches!(
        result,
        Err(Error::Open { reason }) if reason == "Permission denied"
    ));
}

#[test]
fn failed_commands_keep_readings_with_a_note() -> Outcome {
    let report = parse(br#"{"temperature":{"current":30}}"#, 4)?;
    assert!(report.note.is_some());
    assert_eq!(report.readings.len(), 1);
    Ok(())
}
