use super::{_payload, Error, Wifi, profile, share};
use crate::model::Security;

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn personal_qr_escapes_delimiters_and_preserves_hidden_flag() {
    let payload = _payload(
        Wifi {
            name: "a;,:\"\\",
            security: &Security::Psk,
            hidden: true,
        },
        "password;",
    );
    assert_eq!(
        payload.as_str(),
        r#"WIFI:T:WPA;S:a\;\,\:\"\\;P:password\;;H:true;;"#
    );
}

#[test]
fn profile_filename_cannot_escape_iwd_directory() {
    for (ssid, expected) in [
        ("Home _-1", "Home _-1"),
        ("../x", "=2e2e2f78"),
        ("café", "=636166c3a9"),
    ] {
        assert_eq!(profile::filename(ssid), expected);
    }
}

#[test]
fn profile_password_uses_iwd_keyfile_escaping() -> Outcome {
    let password = profile::passphrase(
        "[Security]\nPassphrase=\\sabc\\t\\r\\n\\\\\\s\n",
    )?;
    assert_eq!(password.as_str(), " abc\t\r\n\\ ");
    Ok(())
}

#[test]
fn missing_encrypted_and_invalid_passwords_are_distinct_errors() {
    let parse = profile::passphrase;
    for missing in [
        "[Settings]\nPassphrase=wrong",
        "[Security]\nPreSharedKey=123",
    ] {
        assert!(matches!(parse(missing), Err(Error::Unrecoverable)));
    }
    let encrypted =
        "[Security]\nPassphrase=x\nEncryptedSecurity=secret";
    assert!(matches!(parse(encrypted), Err(Error::Encrypted)));
    let blank = "[Security]\nPassphrase=";
    assert!(matches!(parse(blank), Err(Error::Blank)));
    let escape = "[Security]\nPassphrase=bad\\x";
    assert!(matches!(parse(escape), Err(Error::Escape)));
    let duplicate = "[Security]\nPassphrase=a\nPassphrase=b";
    assert!(matches!(parse(duplicate), Err(Error::Duplicate)));
}

#[test]
fn enterprise_profiles_cannot_be_shared_as_personal_qr() {
    let shared = share(
        Wifi {
            name: "Office",
            security: &Security::Enterprise,
            hidden: false,
        },
        None,
    );
    assert!(matches!(
        shared,
        Err(Error::Unshareable {
            security: Security::Enterprise
        })
    ));
}

#[test]
fn psk_share_without_a_state_directory_is_an_error() {
    let shared = share(
        Wifi {
            name: "Home",
            security: &Security::Psk,
            hidden: false,
        },
        None,
    );
    assert!(matches!(shared, Err(Error::NoStateDirectory)));
}

#[test]
fn open_network_qr_does_not_require_profile_access() -> Outcome {
    let code = share(
        Wifi {
            name: "Guest",
            security: &Security::Open,
            hidden: false,
        },
        None,
    )?;
    assert!(code.width > 21);
    assert!(code.height > 10);
    assert_eq!(code.image.lines().count(), usize::from(code.height));
    Ok(())
}
