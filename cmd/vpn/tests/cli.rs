use std::{
    error::Error,
    process::{Command, Output, Stdio},
};

type Outcome = Result<(), Box<dyn Error>>;

#[test]
fn interactive_mode_requires_a_terminal() -> Outcome {
    let output = Command::new(env!("CARGO_BIN_EXE_vpn"))
        .stdin(Stdio::null())
        .output()?;
    _fails_with(&output, "interactive mode needs a terminal")
}

#[test]
fn adding_an_empty_file_reports_the_validation_failure() -> Outcome {
    let file = tempfile::NamedTempFile::new()?;
    let output = Command::new(env!("CARGO_BIN_EXE_vpn"))
        .args(["add", "ro-bucharest", "--file"])
        .arg(file.path())
        .output()?;
    _fails_with(&output, "configuration is empty")
}

#[test]
fn adding_a_missing_file_names_it() -> Outcome {
    let output = Command::new(env!("CARGO_BIN_EXE_vpn"))
        .args([
            "add",
            "ro-bucharest",
            "--file",
            "/nonexistent/wg0.conf",
        ])
        .output()?;
    _fails_with(&output, "/nonexistent/wg0.conf")
}

#[test]
fn listing_without_a_store_says_how_to_initialize_it() -> Outcome {
    let data = tempfile::tempdir()?;
    let output = Command::new(env!("CARGO_BIN_EXE_vpn"))
        .arg("list")
        .env("XDG_DATA_HOME", data.path())
        .output()?;
    _fails_with(&output, "run vpn init --recipient")
}

#[test]
fn listing_reads_the_shared_root_and_folds_conf_suffixes() -> Outcome
{
    use std::{fs, os::unix::fs::PermissionsExt};
    let data = tempfile::tempdir()?;
    let root = data.path().join("yx-secrets");
    let profiles = root.join("vpn");
    fs::create_dir_all(&profiles)?;
    for directory in [&root, &profiles] {
        fs::set_permissions(
            directory,
            fs::Permissions::from_mode(0o700),
        )?;
    }
    fs::write(root.join(".gpg-id"), "A".repeat(40))?;
    for entry in ["paris.gpg", "paris.conf.gpg", "rome.conf.gpg"] {
        fs::write(profiles.join(entry), b"never decrypted")?;
    }
    let output = Command::new(env!("CARGO_BIN_EXE_vpn"))
        .arg("list")
        .env("XDG_DATA_HOME", data.path())
        .output()?;
    let stdout = String::from_utf8(output.stdout)?;
    assert!(output.status.success(), "{stdout}");
    assert_eq!(stdout.matches("paris").count(), 1, "{stdout}");
    assert_eq!(stdout.matches("rome").count(), 1, "{stdout}");
    assert!(!stdout.contains(".conf"), "{stdout}");
    Ok(())
}

#[test]
fn invalid_profile_names_are_rejected_before_any_work() -> Outcome {
    let output = Command::new(env!("CARGO_BIN_EXE_vpn"))
        .args(["rename", "ro-bucharest", "../escape"])
        .output()?;
    _fails_with(&output, "invalid name")
}

#[test]
fn privileged_commands_are_available_in_the_same_binary() -> Outcome {
    let output = Command::new(env!("CARGO_BIN_EXE_vpn"))
        .args(["__root", "--help"])
        .output()?;
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout)?;
    for command in ["on", "off", "status", "inactive"] {
        assert!(help.contains(command), "missing {command}");
    }
    Ok(())
}

fn _fails_with(output: &Output, text: &str) -> Outcome {
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr.clone())?;
    assert!(
        stderr.contains(text),
        "stderr lacks {text:?}:\n{stderr}"
    );
    Ok(())
}
