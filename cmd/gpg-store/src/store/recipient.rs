use super::{
    error::{
        EncryptSnafu, Error, FingerprintSnafu, KeysSnafu,
        NotInitializedSnafu, ProbeSnafu, PublishSnafu, ReadSnafu,
        RecipientChangedSnafu, RecipientRequiredSnafu,
        RecipientSnafu, TemporarySnafu, UnprovenSnafu,
        UnusableKeySnafu,
    },
    private,
};
use crate::{crypto, keys};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    io::{ErrorKind, Read, Write},
    path::Path,
};
use tempfile::NamedTempFile;

const MARKER: &str = ".gpg-id";

const PROBE: &[u8] = b"gpg-store initialization";

const MAX_MARKER: u64 = 129;

pub fn initialize_recipient(
    directory: &Path,
    requested: Option<&str>,
) -> Result<(), Error> {
    if private::exists(&directory.join(MARKER))? {
        return _confirm(directory, requested);
    }
    let requested = requested.context(RecipientRequiredSnafu)?;
    let recipient = check_recipient(requested)?;
    _publish(directory, &recipient)
}

// the fingerprint, once its secret key proved that it can encrypt and decrypt
pub fn check_recipient(requested: &str) -> Result<String, Error> {
    let recipient =
        keys::fingerprint(requested).context(FingerprintSnafu)?;
    _usable(&recipient)?;
    _probe(&recipient)?;
    Ok(recipient)
}

pub fn read_recipient(directory: &Path) -> Result<String, Error> {
    let path = directory.join(MARKER);
    let file = match private::file(&path) {
        Err(Error::Open { source, .. })
            if source.kind() == ErrorKind::NotFound =>
        {
            return NotInitializedSnafu { dir: directory }.fail();
        }
        opened => opened?,
    };
    let mut text = String::new();
    file.take(MAX_MARKER)
        .read_to_string(&mut text)
        .context(ReadSnafu { path: &path })?;
    keys::fingerprint(text.trim()).context(RecipientSnafu { path })
}

fn _confirm(
    directory: &Path,
    requested: Option<&str>,
) -> Result<(), Error> {
    let current = read_recipient(directory)?;
    let Some(requested) = requested else {
        return Ok(());
    };
    let requested =
        keys::fingerprint(requested).context(FingerprintSnafu)?;
    ensure!(current == requested, RecipientChangedSnafu { current });
    Ok(())
}

fn _usable(recipient: &str) -> Result<(), Error> {
    let keys = keys::keys().context(KeysSnafu)?;
    ensure!(
        keys.iter()
            .any(|key| key.fingerprint == recipient && key.usable),
        UnusableKeySnafu {
            fingerprint: recipient
        }
    );
    Ok(())
}

fn _probe(recipient: &str) -> Result<(), Error> {
    let encrypted = crypto::encrypt(recipient, PROBE)
        .context(EncryptSnafu { recipient })?;
    let decrypted = crypto::decrypt_bytes(&encrypted)
        .context(ProbeSnafu { recipient })?;
    ensure!(
        decrypted.as_slice() == PROBE,
        UnprovenSnafu { recipient }
    );
    Ok(())
}

fn _publish(directory: &Path, recipient: &str) -> Result<(), Error> {
    let marker = directory.join(MARKER);
    let mut file = NamedTempFile::new_in(directory)
        .context(TemporarySnafu { dir: directory })?;
    writeln!(file, "{recipient}")
        .and_then(|()| file.as_file().sync_all())
        .context(TemporarySnafu { dir: directory })?;
    file.persist_noclobber(&marker)
        .context(PublishSnafu { path: &marker })?;
    private::sync(directory)
}
