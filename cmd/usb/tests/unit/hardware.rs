use super::{icon, read, tree_label};
use std::{error::Error, fs, os::unix::fs::symlink};

type Outcome = Result<(), Box<dyn Error>>;

#[test]
fn composite_device_takes_class_and_driver_from_its_interface()
-> Outcome {
    let fixture = tempfile::tempdir()?;
    let device = fixture.path().join("2-1.3");
    let interface = fixture.path().join("2-1.3:1.0");
    fs::create_dir(&device)?;
    fs::create_dir(&interface)?;
    for (name, value) in [
        ("idVendor", "1234"),
        ("idProduct", "5678"),
        ("product", "Test keyboard"),
        ("bDeviceClass", "00"),
        ("speed", "12"),
    ] {
        fs::write(device.join(name), value)?;
    }
    fs::write(interface.join("bInterfaceClass"), "03")?;
    symlink("/sys/bus/usb/drivers/usbhid", interface.join("driver"))?;
    let devices = read(fixture.path())?;
    assert_eq!(devices.len(), 1);
    let device = devices.first().ok_or("missing test USB device")?;
    assert_eq!(device.class, "HID");
    assert_eq!(device.icon(), icon::KEYBOARD);
    let driver =
        &device.interfaces.first().ok_or("missing interface")?.driver;
    assert_eq!(driver, "usbhid");
    assert!(tree_label(device, true).starts_with("  ├─"));
    assert!(tree_label(device, true).contains(icon::KEYBOARD));
    assert_eq!(tree_label(device, false), "  ├─ 2-1.3 Test keyboard");
    Ok(())
}
