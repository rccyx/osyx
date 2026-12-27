use super::fixture::{Checked, Fixture, Outcome, failure, success};
use std::{
    fs,
    os::unix::fs::{MetadataExt, PermissionsExt, symlink},
    path::Path,
    process::Output,
};

// one leg of a round trip, through a recipient key or the passphrase file
struct Leg<'a> {
    _fixture: &'a Fixture,
    _key: Option<&'a str>,
}

#[test]
fn folder_is_replaced_and_restored_in_both_encryption_modes()
-> Outcome {
    let fixture = Fixture::new()?;
    let key = fixture.key()?;
    let folder = fixture.path().join("tests");
    let content = folder.join(".data");
    fs::create_dir_all(folder.join("empty"))?;
    fs::write(&content, b"directory backup")?;
    fs::set_permissions(&content, fs::Permissions::from_mode(0o640))?;
    fs::hard_link(&content, folder.join("hard-link"))?;
    symlink(".data", folder.join("symlink"))?;
    fs::create_dir(folder.join(".git"))?;
    fs::write(folder.join(".git/HEAD"), b"ref: refs/heads/main\n")?;
    fs::write(folder.join(".gitignore"), b"*.secret\n")?;
    fs::write(folder.join("local.secret"), b"ignored contents")?;
    let encrypted = fixture.path().join("tests.tar.gpg");
    for key in [None, Some(key.as_str())] {
        let leg = Leg {
            _fixture: &fixture,
            _key: key,
        };
        success(leg._encrypt("tests/")?)?;
        assert!(encrypted.is_file());
        assert!(!folder.exists());
        success(leg._decrypt("tests.tar.gpg")?)?;
        assert!(!encrypted.exists());
        _restored(&folder)?;
    }
    Ok(())
}

#[test]
fn regular_tar_and_empty_file_are_replaced_as_files() -> Outcome {
    let fixture = Fixture::new()?;
    let path = fixture.path().join("data.tar");
    fs::write(&path, [])?;
    success(fixture.symmetric(&[
        "encrypt",
        "--yes",
        "--passphrase",
        "data.tar",
    ])?)?;
    assert!(!path.exists());
    success(fixture.symmetric(&[
        "decrypt",
        "--yes",
        "data.tar.gpg",
    ])?)?;
    assert_eq!(fs::read(path)?, b"");
    assert!(!fixture.path().join("data.tar.gpg").exists());
    Ok(())
}

#[test]
fn failed_or_unapproved_replacements_keep_both_paths() -> Outcome {
    let fixture = Fixture::new()?;
    let path = fixture.path().join("note");
    let encrypted = fixture.path().join("note.gpg");
    let encrypt = ["encrypt", "--yes", "--passphrase", "note"];
    fs::write(&path, b"private")?;
    failure(
        fixture.symmetric(&["encrypt", "--passphrase", "note"])?,
        "--yes",
    )?;
    assert_eq!(fs::read(&path)?, b"private");
    assert!(!encrypted.exists());
    fs::write(&encrypted, b"existing destination")?;
    failure(
        fixture.symmetric(&encrypt)?,
        "destination already exists",
    )?;
    assert_eq!(fs::read(&path)?, b"private");
    assert_eq!(fs::read(&encrypted)?, b"existing destination");
    fs::remove_file(&encrypted)?;
    success(fixture.symmetric(&encrypt)?)?;
    let ciphertext = fs::read(&encrypted)?;
    assert!(!path.exists());
    fs::write(&path, b"existing plaintext")?;
    let decrypt = ["decrypt", "--yes", "note.gpg"];
    failure(fixture.symmetric(&decrypt)?, "publish")?;
    assert_eq!(fs::read(&path)?, b"existing plaintext");
    assert_eq!(fs::read(&encrypted)?, ciphertext);
    fs::remove_file(&path)?;
    fs::write(fixture.path().join("passphrase"), "wrong password\n")?;
    failure(fixture.symmetric(&decrypt)?, "GnuPG failed")?;
    assert!(!path.exists());
    assert_eq!(fs::read(&encrypted)?, ciphertext);
    Ok(())
}

#[test]
fn default_key_round_trip_replaces_file_and_stdout_keeps_ciphertext()
-> Outcome {
    let fixture = Fixture::new()?;
    fixture.default_key()?;
    let path = fixture.path().join("report");
    let encrypted = fixture.path().join("report.gpg");
    fs::write(&path, b"public-key payload")?;
    success(fixture.gpgyx(&[
        "--no-prompt",
        "encrypt",
        "--yes",
        "report",
    ])?)?;
    assert!(!path.exists());
    let output = success(fixture.gpgyx(&[
        "--no-prompt",
        "decrypt",
        "--stdout",
        "report.gpg",
    ])?)?;
    assert_eq!(output.stdout, b"public-key payload");
    assert!(encrypted.is_file());
    success(fixture.gpgyx(&[
        "--no-prompt",
        "decrypt",
        "--yes",
        "report.gpg",
    ])?)?;
    assert_eq!(fs::read(path)?, b"public-key payload");
    assert!(!encrypted.exists());
    Ok(())
}

#[test]
fn signatures_verify_the_original_bytes() -> Outcome {
    let fixture = Fixture::new()?;
    let key = fixture.key()?;
    let path = fixture.path().join("signed");
    fs::write(&path, b"original")?;
    success(fixture.gpgyx(&[
        "--no-prompt",
        "sign",
        "--key",
        &key,
        "signed",
    ])?)?;
    let verified = success(fixture.gpgyx(&[
        "verify",
        "signed.sig",
        "signed",
    ])?)?;
    assert!(String::from_utf8(verified.stdout)?.contains(&key));
    fs::write(path, b"changed")?;
    failure(
        fixture.gpgyx(&["verify", "signed.sig", "signed"])?,
        "GnuPG failed",
    )?;
    Ok(())
}

#[test]
fn encrypting_without_a_default_key_keeps_the_source() -> Outcome {
    let fixture = Fixture::new()?;
    let path = fixture.path().join("draft");
    fs::write(&path, b"unsent")?;
    failure(
        fixture.gpgyx(&[
            "--no-prompt",
            "encrypt",
            "--yes",
            "draft",
        ])?,
        "no default key configured",
    )?;
    assert_eq!(fs::read(&path)?, b"unsent");
    assert!(!fixture.path().join("draft.gpg").exists());
    Ok(())
}

#[test]
fn decrypting_without_the_private_key_names_it() -> Outcome {
    let fixture = Fixture::new()?;
    let key = fixture.key()?;
    let path = fixture.path().join("letter");
    fs::write(&path, b"sealed")?;
    success(fixture.gpgyx(&[
        "--no-prompt",
        "encrypt",
        "--yes",
        "--to",
        &key,
        "letter",
    ])?)?;
    fixture.gpg(&[
        "--batch",
        "--yes",
        "--delete-secret-keys",
        &key,
    ])?;
    let encrypted = fixture.path().join("letter.gpg");
    let ciphertext = fs::read(&encrypted)?;
    failure(
        fixture.gpgyx(&[
            "--no-prompt",
            "decrypt",
            "--yes",
            "letter.gpg",
        ])?,
        "missing private key",
    )?;
    assert_eq!(fs::read(&encrypted)?, ciphertext);
    assert!(!path.exists());
    Ok(())
}

impl Leg<'_> {
    fn _encrypt(&self, path: &str) -> Checked<Output> {
        let Some(key) = self._key else {
            return self._fixture.symmetric(&[
                "encrypt",
                "--yes",
                "--passphrase",
                path,
            ]);
        };
        self._fixture.gpgyx(&[
            "--no-prompt",
            "encrypt",
            "--yes",
            "--to",
            key,
            path,
        ])
    }

    fn _decrypt(&self, path: &str) -> Checked<Output> {
        if self._key.is_some() {
            return self._fixture.gpgyx(&[
                "--no-prompt",
                "decrypt",
                "--yes",
                path,
            ]);
        }
        self._fixture.symmetric(&["decrypt", "--yes", path])
    }
}

// contents, ignored files, modes, hard links and symlinks all survive
fn _restored(folder: &Path) -> Outcome {
    let content = folder.join(".data");
    assert!(folder.join("empty").is_dir());
    assert_eq!(fs::read(&content)?, b"directory backup");
    assert_eq!(
        fs::read(folder.join(".git/HEAD"))?,
        b"ref: refs/heads/main\n"
    );
    assert_eq!(
        fs::read(folder.join("local.secret"))?,
        b"ignored contents"
    );
    assert_eq!(
        fs::metadata(&content)?.permissions().mode() & 0o777,
        0o640
    );
    assert_eq!(
        fs::metadata(&content)?.ino(),
        fs::metadata(folder.join("hard-link"))?.ino()
    );
    assert_eq!(
        fs::read_link(folder.join("symlink"))?,
        Path::new(".data")
    );
    Ok(())
}
