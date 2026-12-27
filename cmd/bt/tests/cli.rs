use std::process::Command;

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn help_does_not_require_a_bluetooth_daemon() -> Outcome {
    let result = Command::new(env!("CARGO_BIN_EXE_bt"))
        .arg("--help")
        .output()?;
    assert!(result.status.success());
    let help = String::from_utf8(result.stdout)?;
    for command in [
        "adapters",
        "scan",
        "paired",
        "connect",
        "disconnect",
        "forget",
        "trust",
        "pairable",
    ] {
        assert!(
            help.contains(command),
            "{command} missing from help"
        );
    }
    Ok(())
}

#[test]
fn scan_duration_outside_bounds_fails_before_opening_dbus() -> Outcome
{
    for duration in ["0", "121"] {
        let result = Command::new(env!("CARGO_BIN_EXE_bt"))
            .args(["scan", "--seconds", duration])
            .output()?;
        assert!(!result.status.success());
        let message = String::from_utf8(result.stderr)?;
        assert!(message.contains("--seconds"));
        assert!(!message.contains("system D-Bus"));
    }
    Ok(())
}
