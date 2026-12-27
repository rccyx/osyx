use super::{Name, Plaintext, Rename};
use gpg_store::{Entry, Store as Vault, StoreError as VaultError};
use snafu::{OptionExt, ResultExt, Snafu, ensure};
use std::{env, path::PathBuf};
use zeroize::Zeroizing;

pub struct Store {
    _vault: Vault,
}

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(display(
        "can't locate the profile store: set XDG_DATA_HOME or HOME to an absolute path"
    ))]
    Location,

    #[snafu(transparent)]
    Vault { source: VaultError },

    #[snafu(display("profile {name} already exists"))]
    Exists { name: Name },

    #[snafu(display(
        "saved {} but couldn't remove the old profile {}",
        rename.to,
        rename.from
    ))]
    Leftover { rename: Rename, source: VaultError },
}

const SECRETS: &str = "yx-secrets";

const NAMESPACE: &str = "vpn";

// profiles saved straight from a provider's file keep its suffix, so
// `paris.conf.gpg` is the same profile as `paris.gpg`
const SUFFIX: &str = ".conf";

impl Store {
    pub fn open() -> Result<Self, Error> {
        Ok(Self {
            _vault: Vault::new(_directory()?, NAMESPACE)?,
        })
    }

    pub fn initialize(&self, recipient: &str) -> Result<(), Error> {
        Ok(self._vault.initialize(Some(recipient))?)
    }

    pub fn path(&self, name: &Name) -> Result<PathBuf, Error> {
        Ok(self._vault.path(&self._stored(name)?)?)
    }

    pub fn read(
        &self,
        name: &Name,
    ) -> Result<Zeroizing<Vec<u8>>, Error> {
        Ok(self._vault.read(&self._stored(name)?)?)
    }

    pub fn read_cached(
        &self,
        name: &Name,
    ) -> Result<Zeroizing<Vec<u8>>, Error> {
        Ok(self._vault.read_cached(&self._stored(name)?)?)
    }

    pub fn add(&self, profile: Plaintext<'_>) -> Result<(), Error> {
        let name = _canonical(profile.name);
        ensure!(!self._exists(&name)?, ExistsSnafu { name });
        Ok(self._vault.write(Entry {
            name: &name,
            plaintext: profile.config,
            replace: false,
        })?)
    }

    // a store that was never initialized -> absent
    pub fn list(&self) -> Result<Option<Vec<Name>>, Error> {
        match self._vault.list() {
            Ok(names) => Ok(Some(_folded(&names))),
            Err(VaultError::NotInitialized { .. }) => Ok(None),
            Err(source) => Err(source.into()),
        }
    }

    pub fn rename(&self, rename: &Rename) -> Result<(), Error> {
        // checked before decrypting so a doomed rename never prompts
        // for the GPG passphrase
        let to = _canonical(&rename.to);
        ensure!(!self._exists(&to)?, ExistsSnafu { name: to });
        let config =
            self._vault.read(&self._stored(&rename.from)?)?;
        self._vault.write(Entry {
            name: &to,
            plaintext: &config,
            replace: false,
        })?;
        self._purge(&rename.from).context(LeftoverSnafu {
            rename: rename.clone(),
        })
    }

    pub fn remove(&self, name: &Name) -> Result<(), Error> {
        Ok(self._purge(name)?)
    }

    // removes every stored form, so a legacy copy never resurfaces
    fn _purge(&self, name: &Name) -> Result<(), VaultError> {
        let stored = self._present(name)?;
        if stored.is_empty() {
            return self._vault.remove(&_canonical(name));
        }
        stored.iter().try_for_each(|form| self._vault.remove(form))
    }

    fn _stored(&self, name: &Name) -> Result<Name, VaultError> {
        Ok(self
            ._present(name)?
            .into_iter()
            .next()
            .unwrap_or_else(|| _canonical(name)))
    }

    fn _exists(&self, name: &Name) -> Result<bool, Error> {
        Ok(!self._present(name)?.is_empty())
    }

    fn _present(&self, name: &Name) -> Result<Vec<Name>, VaultError> {
        _forms(name)
            .into_iter()
            .filter_map(|form| match self._held(&form) {
                Ok(true) => Some(Ok(form)),
                Ok(false) => None,
                Err(source) => Some(Err(source)),
            })
            .collect()
    }

    fn _held(&self, form: &Name) -> Result<bool, VaultError> {
        match self._vault.path(form) {
            Ok(_) => Ok(true),
            Err(VaultError::Missing { .. }) => Ok(false),
            Err(source) => Err(source),
        }
    }
}

fn _folded(names: &[Name]) -> Vec<Name> {
    let mut folded: Vec<_> = names.iter().map(_canonical).collect();
    folded.sort_unstable_by(|left, right| {
        left.as_str().cmp(right.as_str())
    });
    folded.dedup();
    folded
}

fn _canonical(name: &Name) -> Name {
    name.as_str()
        .strip_suffix(SUFFIX)
        .and_then(|stem| Name::parse(stem).ok())
        .unwrap_or_else(|| name.clone())
}

// the plain form first, so `<name>.gpg` wins over `<name>.conf.gpg`
fn _forms(name: &Name) -> Vec<Name> {
    let canonical = _canonical(name);
    let legacy = Name::parse(&format!("{canonical}{SUFFIX}")).ok();
    std::iter::once(canonical).chain(legacy).collect()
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
