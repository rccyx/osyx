mod error;

use crate::otp::{self, Secret};
use error::{EncodingSnafu, LocationSnafu, TooLargeSnafu};
use gpg_store::{Entry, Name, Store, StoreError};
use snafu::{OptionExt, ResultExt, ensure};
use std::{env, path::PathBuf};
use zeroize::Zeroizing;

pub use error::Error;

pub struct Accounts {
    _store: Store,
}

#[derive(Clone, Copy)]
pub struct AccountInput<'a> {
    pub name: &'a Name,
    pub secret: &'a str,
    pub replace: bool,
}

const SECRETS: &str = "yx-secrets";

const NAMESPACE: &str = "tfa";

const MAX_SECRET: usize = 4096;

impl Accounts {
    pub fn open() -> Result<Self, Error> {
        Ok(Self {
            _store: Store::new(_directory()?, NAMESPACE)?,
        })
    }

    pub fn initialize(&self, fingerprint: &str) -> Result<(), Error> {
        Ok(self._store.initialize(Some(fingerprint))?)
    }

    pub fn list(&self) -> Result<Vec<Name>, Error> {
        Ok(self._store.list()?)
    }

    pub fn recipient(&self) -> Result<String, Error> {
        Ok(self._store.recipient()?)
    }

    // the secret is checked before encryption, so a typo never gets stored
    pub fn save(
        &self,
        account: AccountInput<'_>,
    ) -> Result<(), Error> {
        Secret::decode(account.secret)?;
        let normalized = otp::normalize(account.secret);
        self._store.write(Entry {
            name: account.name,
            plaintext: normalized.as_bytes(),
            replace: account.replace,
        })?;
        Ok(())
    }

    pub fn unlock(&self, name: &Name) -> Result<Secret, Error> {
        let plaintext: Zeroizing<Vec<u8>> = self._store.read(name)?;
        ensure!(plaintext.len() <= MAX_SECRET, TooLargeSnafu);
        let text =
            std::str::from_utf8(&plaintext).context(EncodingSnafu)?;
        Ok(Secret::decode(text)?)
    }

    pub fn remove(&self, name: &Name) -> Result<(), Error> {
        Ok(self._store.remove(name)?)
    }

    // any other failure counts as initialized, so loading reports it
    pub fn initialized(&self) -> bool {
        !matches!(
            self._store.recipient(),
            Err(StoreError::NotInitialized { .. })
        )
    }
}

fn _directory() -> Result<PathBuf, Error> {
    let data = _absolute("XDG_DATA_HOME")
        .or_else(|| {
            _absolute("HOME")
                .map(|home| home.join(".local").join("share"))
        })
        .context(LocationSnafu)?;
    Ok(data.join(SECRETS))
}

fn _absolute(variable: &str) -> Option<PathBuf> {
    env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}
