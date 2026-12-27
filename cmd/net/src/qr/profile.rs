use super::error::{
    BlankSnafu, DuplicateSnafu, EncryptedSnafu, Error, EscapeSnafu,
    OpenSnafu, OversizedSnafu, ReadSnafu, UnrecoverableSnafu,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{fmt::Write as _, fs::File, io::Read, path::Path};
use zeroize::Zeroizing;

const MAX_PROFILE: u64 = 1024 * 1024;

pub(super) fn password(
    name: &str,
    directory: &Path,
) -> Result<Zeroizing<String>, Error> {
    let path = directory.join(format!("{}.psk", filename(name)));
    let file =
        File::open(&path).context(OpenSnafu { path: &path })?;
    let mut content = Zeroizing::new(String::new());
    file.take(MAX_PROFILE.saturating_add(1))
        .read_to_string(&mut content)
        .context(ReadSnafu { path: &path })?;
    let fits = u64::try_from(content.len())
        .is_ok_and(|length| length <= MAX_PROFILE);
    ensure!(fits, OversizedSnafu { path: &path });
    passphrase(&content)
}

pub(super) fn filename(ssid: &str) -> String {
    if ssid.bytes().all(|byte| {
        byte.is_ascii_alphanumeric() || b" _-".contains(&byte)
    }) {
        return ssid.to_owned();
    }
    ssid.bytes().fold(String::from("="), |mut encoded, byte| {
        // writing into a String can't fail
        let _written = write!(encoded, "{byte:02x}");
        encoded
    })
}

pub(super) fn passphrase(
    content: &str,
) -> Result<Zeroizing<String>, Error> {
    let mut security = false;
    let mut found = None;
    for line in content.lines().map(str::trim_start) {
        if line.starts_with('[') {
            security = line.trim_end() == "[Security]";
            continue;
        }
        if !security || line.starts_with(['#', ';']) {
            continue;
        }
        match line.split_once('=') {
            Some((key, _)) if key.trim() == "EncryptedSecurity" => {
                return EncryptedSnafu.fail();
            }
            Some((key, value)) if key.trim() == "Passphrase" => {
                ensure!(found.is_none(), DuplicateSnafu);
                found = Some(value);
            }
            _ => (),
        }
    }
    let decoded = _unescape(found.context(UnrecoverableSnafu)?)?;
    ensure!(!decoded.is_empty(), BlankSnafu);
    Ok(decoded)
}

fn _unescape(value: &str) -> Result<Zeroizing<String>, Error> {
    let mut decoded = Zeroizing::new(String::new());
    let mut chars = value.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            decoded.push(ch);
            continue;
        }
        decoded.push(match chars.next() {
            Some('s') => ' ',
            Some('t') => '\t',
            Some('r') => '\r',
            Some('n') => '\n',
            Some('\\') => '\\',
            _ => return EscapeSnafu.fail(),
        });
    }
    Ok(decoded)
}
