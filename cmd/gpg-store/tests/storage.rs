use gpg_store::{Entry, Name, Store, StoreError};
use std::{
    error::Error,
    fs,
    os::unix::fs::{MetadataExt, PermissionsExt},
    process::Command,
};

type Outcome = Result<(), Box<dyn Error>>;

#[test]
fn escaped_gpg_user_ids_preserve_utf8_without_terminal_controls() {
    assert_eq!(
        gpg_store::decode_user_id(r"Jos\xc3\xa9\x3a Ops\x1b"),
        "José: Ops"
    );
}

#[test]
fn encrypted_entries_round_trip_and_existing_entries_are_not_overwritten()
-> Outcome {
    if !_isolated(
        "encrypted_entries_round_trip_and_existing_entries_are_not_overwritten",
    )? {
        return Ok(());
    }
    let directory = tempfile::tempdir()?;
    let store = _initialized(&directory.path().join("store"))?;
    let name = Name::parse("work.vpn-2026")?;
    store.write(Entry {
        name: &name,
        plaintext: b"original secret",
        replace: false,
    })?;
    let overwrite = store.write(Entry {
        name: &name,
        plaintext: b"replacement",
        replace: false,
    });
    assert!(matches!(overwrite, Err(StoreError::Exists { .. })));
    assert_eq!(store.read(&name)?.as_slice(), b"original secret");
    assert!(
        !fs::read(store.path(&name)?)?
            .windows(b"original secret".len())
            .any(|bytes| bytes == b"original secret")
    );
    assert_eq!(
        fs::metadata(store.path(&name)?)?.mode() & 0o777,
        0o600
    );
    assert_eq!(store.list()?, [name]);
    Ok(())
}

#[test]
fn verified_replacement_and_removal_update_the_encrypted_store()
-> Outcome {
    if !_isolated(
        "verified_replacement_and_removal_update_the_encrypted_store",
    )? {
        return Ok(());
    }
    let directory = tempfile::tempdir()?;
    let store = _initialized(&directory.path().join("store"))?;
    let name = Name::parse("bucharest_02.conf")?;
    store.write(Entry {
        name: &name,
        plaintext: b"first",
        replace: false,
    })?;
    store.write(Entry {
        name: &name,
        plaintext: b"second",
        replace: true,
    })?;
    assert_eq!(store.read(&name)?.as_slice(), b"second");
    store.remove(&name)?;
    assert!(store.list()?.is_empty());
    Ok(())
}

#[test]
fn reading_a_missing_entry_names_it() -> Outcome {
    if !_isolated("reading_a_missing_entry_names_it")? {
        return Ok(());
    }
    let directory = tempfile::tempdir()?;
    let store = _initialized(&directory.path().join("store"))?;
    let name = Name::parse("never-written")?;
    let read = store.read(&name);
    assert!(matches!(
        read,
        Err(StoreError::Missing { name: missing }) if missing == name
    ));
    Ok(())
}

#[test]
fn listing_an_uninitialized_store_reports_it() -> Outcome {
    let directory = tempfile::tempdir()?;
    let store = Store::new(directory.path().join("absent"), "tfa")?;
    assert!(matches!(
        store.list(),
        Err(StoreError::NotInitialized { .. })
    ));
    Ok(())
}

#[test]
fn shared_store_directories_are_rejected() -> Outcome {
    let directory = tempfile::tempdir()?;
    fs::set_permissions(
        directory.path(),
        fs::Permissions::from_mode(0o755),
    )?;
    let store = Store::new(directory.path().to_path_buf(), "tfa")?;
    assert!(matches!(
        store.list(),
        Err(StoreError::InsecureDirectory { .. })
    ));
    Ok(())
}

#[test]
fn namespaces_share_the_root_recipient_but_not_entries() -> Outcome {
    if !_isolated(
        "namespaces_share_the_root_recipient_but_not_entries",
    )? {
        return Ok(());
    }
    let directory = tempfile::tempdir()?;
    let root = directory.path().join("store");
    let tfa = _initialized(&root)?;
    let vpn = Store::new(root.clone(), "vpn")?;
    assert!(root.join(".gpg-id").is_file());
    assert!(!root.join("tfa/.gpg-id").exists());
    assert_eq!(vpn.recipient()?, tfa.recipient()?);
    assert!(vpn.list()?.is_empty());
    let name = Name::parse("paris")?;
    vpn.write(Entry {
        name: &name,
        plaintext: b"wireguard",
        replace: false,
    })?;
    assert_eq!(fs::metadata(root.join("vpn"))?.mode() & 0o777, 0o700);
    assert_eq!(vpn.read(&name)?.as_slice(), b"wireguard");
    assert_eq!(vpn.list()?, [name]);
    assert!(tfa.list()?.is_empty());
    Ok(())
}

#[test]
fn namespaces_that_escape_the_root_are_rejected() {
    for namespace in ["..", "../tfa", "a/b", ""] {
        assert!(matches!(
            Store::new("/tmp".into(), namespace),
            Err(StoreError::Namespace { .. })
        ));
    }
}

#[test]
fn names_that_escape_the_store_are_rejected() {
    for value in [
        "../secret",
        "-option",
        "nested/account",
        "",
        ".hidden",
        "résumé",
    ] {
        assert!(Name::parse(value).is_err(), "accepted {value:?}");
    }
}

fn _initialized(
    path: &std::path::Path,
) -> Result<Store, Box<dyn Error>> {
    let store = Store::new(path.to_path_buf(), "tfa")?;
    let key = gpg_store::keys()?
        .into_iter()
        .find(|key| key.usable)
        .ok_or("isolated test key missing")?;
    store.initialize(Some(&key.fingerprint))?;
    Ok(store)
}

// gpg needs its own home per test, so each scenario reruns itself in a
// child process with an isolated GNUPGHOME and a fresh key
fn _isolated(test: &str) -> Result<bool, Box<dyn Error>> {
    if std::env::var_os("GPG_STORE_TEST_CHILD").is_some() {
        return Ok(true);
    }
    let home = tempfile::tempdir()?;
    fs::set_permissions(
        home.path(),
        fs::Permissions::from_mode(0o700),
    )?;
    let outcome = _run_isolated(home.path(), test);
    // the agent outlives the test otherwise, and failing to stop it
    // can't change the test outcome
    let _stopped = Command::new("gpgconf")
        .args(["--kill", "all"])
        .env("GNUPGHOME", home.path())
        .status();
    outcome.map(|()| false)
}

fn _run_isolated(home: &std::path::Path, test: &str) -> Outcome {
    let generated = Command::new("gpg")
        .args([
            "--batch",
            "--pinentry-mode",
            "loopback",
            "--passphrase",
            "",
            "--quick-generate-key",
            "Store integration test",
            "rsa2048",
            "encr",
            "0",
        ])
        .env("GNUPGHOME", home)
        .output()?;
    if !generated.status.success() {
        return Err(format!(
            "generate isolated test key: {}",
            String::from_utf8_lossy(&generated.stderr)
        )
        .into());
    }
    let output = Command::new(std::env::current_exe()?)
        .args(["--exact", test, "--nocapture"])
        .env("GNUPGHOME", home)
        .env("GPG_STORE_TEST_CHILD", "1")
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "isolated test failed:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(())
}
