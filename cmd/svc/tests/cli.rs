use std::{error::Error, process::Command};

type Outcome = Result<(), Box<dyn Error>>;

#[test]
fn help_lists_cli_commands() -> Outcome {
    let output = Command::new(env!("CARGO_BIN_EXE_svc"))
        .arg("--help")
        .output()?;
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout)?;
    for command in [
        "start",
        "stop",
        "restart",
        "logs",
        "timers",
        "daemon-reload",
    ] {
        assert!(text.contains(command));
    }
    Ok(())
}

#[test]
fn rejects_unknown_command() -> Outcome {
    let output = Command::new(env!("CARGO_BIN_EXE_svc"))
        .arg("unknown-command")
        .output()?;
    assert!(!output.status.success());
    Ok(())
}

#[test]
#[ignore = "requires a running systemd user instance"]
fn reads_live_user_service_list() -> Outcome {
    let output = Command::new(env!("CARGO_BIN_EXE_svc"))
        .args(["--user", "list"])
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8(output.stdout)?.contains(".service"));
    Ok(())
}
