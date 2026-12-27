use crate::{
    profile::{
        self, InputError, Name, Plaintext, Rename, Source, Store,
        StoreError, ValidationError, validate,
    },
    tunnel::{self, Status, Switch},
};
use snafu::{ResultExt, Snafu};
use std::{fmt, path::PathBuf};
use zeroize::Zeroizing;

pub struct Addition {
    pub name: Name,
    pub source: Source,
}

// decrypted and validated, ready for the privileged side
pub struct Profile {
    name: Name,
    config: Zeroizing<Vec<u8>>,
}

pub enum Outcome {
    Initialized,
    Added(Name),
    Renamed(Rename),
    Removed(Name),
    Connected(Name),
    Unchanged(Name),
    Disconnected(Option<String>),
}

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(transparent)]
    Store { source: StoreError },

    #[snafu(transparent)]
    Input { source: InputError },

    #[snafu(display(
        "profile {name} isn't a usable WireGuard configuration"
    ))]
    Invalid { name: Name, source: ValidationError },

    #[snafu(transparent)]
    Tunnel { source: tunnel::Error },
}

const DETAILS: [&str; 6] =
    ["Address", "DNS", "MTU", "Table", "AllowedIPs", "Endpoint"];

pub fn authenticate() -> Result<(), Error> {
    Ok(tunnel::authenticate()?)
}

pub fn authenticated() -> bool {
    tunnel::authenticated()
}

pub fn profiles() -> Result<Option<Vec<Name>>, Error> {
    Ok(Store::open()?.list()?)
}

pub fn initialize(recipient: &str) -> Result<Outcome, Error> {
    Store::open()?.initialize(recipient)?;
    Ok(Outcome::Initialized)
}

pub fn add(addition: Addition) -> Result<Outcome, Error> {
    let Addition { name, source } = addition;
    let config = profile::input::read(source)?;
    validate::config(&config)
        .context(InvalidSnafu { name: name.clone() })?;
    Store::open()?.add(Plaintext {
        name: &name,
        config: &config,
    })?;
    Ok(Outcome::Added(name))
}

pub fn rename(rename: Rename) -> Result<Outcome, Error> {
    tunnel::ensure_inactive(&rename.from)?;
    Store::open()?.rename(&rename)?;
    Ok(Outcome::Renamed(rename))
}

pub fn remove(name: Name) -> Result<Outcome, Error> {
    tunnel::ensure_inactive(&name)?;
    Store::open()?.remove(&name)?;
    Ok(Outcome::Removed(name))
}

pub fn location(name: &Name) -> Result<PathBuf, Error> {
    Ok(Store::open()?.path(name)?)
}

pub fn prepare(name: Name) -> Result<Profile, Error> {
    let config = Store::open()?.read(&name)?;
    Profile { name, config }.validated()
}

// true when gpg-agent can decrypt the profile without pinentry
pub fn unlocked(name: &Name) -> bool {
    Store::open()
        .and_then(|store| store.read_cached(name))
        .is_ok()
}

// decrypts only with a cached passphrase, never through pinentry
pub fn prepare_cached(name: Name) -> Result<Profile, Error> {
    let config = Store::open()?.read_cached(&name)?;
    Profile { name, config }.validated()
}

pub fn connect(profile: Profile) -> Result<Outcome, Error> {
    let switch = tunnel::connect(Plaintext {
        name: &profile.name,
        config: &profile.config,
    })?;
    Ok(match switch {
        Switch::Connected => Outcome::Connected(profile.name),
        Switch::Unchanged => Outcome::Unchanged(profile.name),
    })
}

pub fn disconnect() -> Result<Outcome, Error> {
    Ok(Outcome::Disconnected(tunnel::disconnect()?))
}

pub fn status() -> Result<Status, Error> {
    Ok(tunnel::status()?)
}

impl Profile {
    pub const fn name(&self) -> &Name {
        &self.name
    }

    fn validated(self) -> Result<Self, Error> {
        let name = self.name.clone();
        validate::config(&self.config)
            .context(InvalidSnafu { name })?;
        Ok(self)
    }

    pub fn details(&self) -> Vec<String> {
        // validation already proved the config is UTF-8, so this borrows
        String::from_utf8_lossy(&self.config)
            .lines()
            .filter_map(|line| {
                let (key, value) = line.split_once('=')?;
                let key = key.trim();
                DETAILS
                    .contains(&key)
                    .then(|| format!("{key}: {}", value.trim()))
            })
            .collect()
    }
}

impl fmt::Display for Outcome {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Initialized => {
                write!(formatter, "profile store initialized")
            }
            Self::Added(name) => write!(formatter, "added {name}"),
            Self::Renamed(rename) => {
                write!(
                    formatter,
                    "renamed {} to {}",
                    rename.from, rename.to
                )
            }
            Self::Removed(name) => {
                write!(formatter, "removed {name}")
            }
            Self::Connected(name) => {
                write!(formatter, "connected to {name}")
            }
            Self::Unchanged(name) => {
                write!(formatter, "already connected to {name}")
            }
            Self::Disconnected(Some(name)) => {
                write!(formatter, "disconnected {name}")
            }
            Self::Disconnected(None) => {
                write!(formatter, "disconnected")
            }
        }
    }
}
