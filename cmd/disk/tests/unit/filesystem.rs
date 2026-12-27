use super::devices;
use crate::filesystem::Error;

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn virtual_source_has_no_drive() -> Outcome {
    assert!(devices("tmpfs")?.is_empty());
    Ok(())
}

#[test]
fn missing_device_fails_instead_of_reading_as_driveless() {
    let result = devices("/dev/osyx-missing-device");
    assert!(matches!(result, Err(Error::Resolve { .. })));
}
