use crate::gpg::{self, Key};
use error::{HomeSnafu, ParseSnafu, ReadSnafu, WriteSnafu};
use serde::Deserialize;
use snafu::{OptionExt, ResultExt};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

pub use error::Error;

mod error;

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub default_key: Option<String>,
}

impl Config {
    // a missing file is the unconfigured state, not a failure
    pub fn load() -> Result<Self, Error> {
        let path = _path()?;
        match fs::read_to_string(&path) {
            Ok(text) => {
                toml::from_str(&text).context(ParseSnafu { path })
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                Ok(Self::default())
            }
            Err(source) => Err(source).context(ReadSnafu { path }),
        }
    }

    // None means no default key was ever chosen
    pub fn key(&self, keys: &[Key]) -> Result<Option<Key>, Error> {
        let Some(fingerprint) = self.default_key.as_deref() else {
            return Ok(None);
        };
        let key = gpg::recipient(
            keys,
            gpg::Recipient {
                fingerprint,
                local: true,
            },
        )?;
        Ok(Some(key))
    }

    // written to a sibling and renamed so a crash never leaves half a file
    pub fn save(key: &Key) -> Result<(), Error> {
        let path = _path()?;
        _write(&path, key).context(WriteSnafu { path: &path })?;
        Ok(())
    }
}

fn _path() -> Result<PathBuf, Error> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(|home| PathBuf::from(home).join(".config"))
        })
        .context(HomeSnafu)?;
    Ok(base.join("gpgyx/config.toml"))
}

fn _write(path: &Path, key: &Key) -> io::Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let mut stage = NamedTempFile::new_in(parent)?;
    writeln!(stage, "default_key = \"{}\"", key.fingerprint)?;
    stage.as_file().sync_all()?;
    stage.persist(path)?;
    fs::File::open(parent)?.sync_all()
}
