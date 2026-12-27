use std::{
    error::Error,
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::{Command, Output},
};

type Outcome = Result<(), Box<dyn Error>>;

fn _store(home: &Path) -> Result<PathBuf, Box<dyn Error>> {
    let root = home.join(".local/share/yx-secrets");
    let path = root.join("tfa");
    fs::create_dir_all(&path)?;
    for directory in [&root, &path] {
        fs::set_permissions(
            directory,
            fs::Permissions::from_mode(0o700),
        )?;
    }
    fs::write(root.join(".gpg-id"), "A".repeat(40))?;
    Ok(path)
}

fn _list(home: &Path) -> Result<Output, Box<dyn Error>> {
    Ok(Command::new(env!("CARGO_BIN_EXE_tfa"))
        .arg("list")
        .env("HOME", home)
        .env_remove("XDG_DATA_HOME")
        .output()?)
}

#[test]
fn lists_encrypted_accounts_in_tfa_without_decryption_or_private_file_modes()
-> Outcome {
    let home = tempfile::tempdir()?;
    let store = _store(home.path())?;
    for name in ["example-work", "example-personal"] {
        let path = store.join(format!("{name}.gpg"));
        fs::write(
            &path,
            b"encrypted content is not opened for decryption",
        )?;
        fs::set_permissions(path, fs::Permissions::from_mode(0o664))?;
    }
    fs::create_dir(home.path().join(".2fa"))?;
    fs::write(
        home.path().join(".2fa/old-account.gpg"),
        b"old location",
    )?;
    let output = _list(home.path())?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout)?,
        "example-personal\nexample-work\n"
    );
    Ok(())
}

#[test]
fn invalid_encrypted_entries_report_the_reason_instead_of_an_empty_list()
-> Outcome {
    let home = tempfile::tempdir()?;
    let store = _store(home.path())?;
    fs::write(home.path().join("elsewhere"), b"ciphertext")?;
    symlink(home.path().join("elsewhere"), store.join("linked.gpg"))?;
    let output = _list(home.path())?;
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr)?;
    assert!(
        stderr.contains("can't open")
            && stderr.contains("linked.gpg")
    );
    Ok(())
}
