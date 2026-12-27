use std::{error::Error, process::Command};

type Outcome = Result<(), Box<dyn Error>>;

#[test]
fn help_lists_storage_and_hardware_commands() -> Outcome {
    let output = Command::new(env!("CARGO_BIN_EXE_usb"))
        .arg("--help")
        .output()?;
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout)?;
    for command in [
        "devices",
        "tree",
        "mount",
        "unmount",
        "eject",
        "browse",
        "flash",
        "backup",
        "format",
        "prepare",
        "--no-icons",
    ] {
        assert!(help.contains(command));
    }
    Ok(())
}

#[test]
fn invalid_filesystem_fails_before_contacting_daemon() -> Outcome {
    let output = Command::new(env!("CARGO_BIN_EXE_usb"))
        .args(["format", "/dev/example", "--fs", "invalid"])
        .output()?;
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)?.contains("invalid value")
    );
    Ok(())
}
