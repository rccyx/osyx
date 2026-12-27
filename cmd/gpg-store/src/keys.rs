use snafu::{ResultExt, Snafu, ensure};
use std::{io, process::Command, string::FromUtf8Error};

#[derive(Clone, Debug)]
pub struct Key {
    pub fingerprint: String,
    pub identity: String,
    pub usable: bool,
}

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(display("can't run gpg to list secret keys"))]
    Spawn { source: io::Error },

    #[snafu(display("gpg couldn't list secret keys: {stderr}"))]
    Listing { stderr: String },

    #[snafu(display("gpg printed a key listing that isn't UTF-8"))]
    Encoding { source: FromUtf8Error },
}

#[derive(Debug, Snafu)]
#[snafu(display(
    "{value:?} isn't a full GPG fingerprint of 40 or 64 hex digits"
))]
pub struct InvalidFingerprint {
    value: String,
}

// colon listings carry the fingerprint or user id in field 10
const RECORD_VALUE: usize = 9;

const CAPABILITIES: usize = 11;

pub fn keys() -> Result<Vec<Key>, Error> {
    let output = Command::new("gpg")
        .args([
            "--batch",
            "--with-colons",
            "--fixed-list-mode",
            "--list-secret-keys",
            "--fingerprint",
        ])
        .output()
        .context(SpawnSnafu)?;
    ensure!(
        output.status.success(),
        ListingSnafu {
            stderr: String::from_utf8_lossy(&output.stderr).trim()
        }
    );
    let listing =
        String::from_utf8(output.stdout).context(EncodingSnafu)?;
    Ok(_parse(&listing))
}

pub fn fingerprint(
    value: &str,
) -> Result<String, InvalidFingerprint> {
    let compact: String = value
        .chars()
        .filter(|ch| !ch.is_ascii_whitespace())
        .collect();
    ensure!(
        matches!(compact.len(), 40 | 64)
            && compact.bytes().all(|byte| byte.is_ascii_hexdigit()),
        InvalidFingerprintSnafu { value }
    );
    Ok(compact.to_ascii_uppercase())
}

#[must_use]
pub fn decode_user_id(value: &str) -> String {
    let mut bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    while let [byte, rest @ ..] = bytes {
        if let [b'\\', b'x', high, low, remaining @ ..] = bytes
            && let Ok(hex) = std::str::from_utf8(&[*high, *low])
            && let Ok(value) = u8::from_str_radix(hex, 16)
        {
            decoded.push(value);
            bytes = remaining;
        } else {
            decoded.push(*byte);
            bytes = rest;
        }
    }
    String::from_utf8_lossy(&decoded)
        .chars()
        .filter(|ch| !ch.is_control())
        .collect()
}

fn _parse(listing: &str) -> Vec<Key> {
    let mut keys: Vec<Key> = Vec::new();
    // the first fpr record after sec belongs to the primary key,
    // later ones belong to subkeys
    let mut primary = false;
    for line in listing.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        let field =
            |index: usize| fields.get(index).copied().unwrap_or("");
        match field(0) {
            "sec" => {
                keys.push(_secret_key(&fields));
                primary = true;
            }
            "ssb" => primary = false,
            "fpr" if primary => {
                _fingerprint(&mut keys, field(RECORD_VALUE));
                primary = false;
            }
            "uid" => _identify(&mut keys, field(RECORD_VALUE)),
            _ => {}
        }
    }
    keys.retain(|key| !key.fingerprint.is_empty());
    keys
}

fn _secret_key(fields: &[&str]) -> Key {
    let validity = fields.get(1).copied().unwrap_or("");
    Key {
        fingerprint: String::new(),
        identity: String::new(),
        usable: !matches!(validity, "r" | "e" | "d" | "i")
            && fields
                .get(CAPABILITIES)
                .is_some_and(|caps| caps.contains('E')),
    }
}

fn _fingerprint(keys: &mut [Key], fingerprint: &str) {
    if let Some(key) = keys.last_mut() {
        key.fingerprint = fingerprint.into();
    }
}

fn _identify(keys: &mut [Key], user_id: &str) {
    if let Some(key) =
        keys.last_mut().filter(|key| key.identity.is_empty())
    {
        key.identity = decode_user_id(user_id);
    }
}
