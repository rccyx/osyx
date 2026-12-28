use super::style::Theme;
use crate::error::{
    Error, HomeSnafu, ParseThemeSnafu, ReadThemeSnafu,
};
use serde::Deserialize;
use snafu::{OptionExt, ResultExt};
use std::{
    env, fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

pub(super) struct ThemeFile {
    _path: PathBuf,
    _loaded: Option<(Instant, Theme)>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    theme: Theme,
}

const THEME_PATH: &str = "osyx/tui/theme.toml";

const REFRESH_INTERVAL: Duration = Duration::from_millis(250);

impl ThemeFile {
    pub(super) fn open() -> Result<Self, Error> {
        Ok(Self {
            _path: Self::_locate()?,
            _loaded: None,
        })
    }

    pub(super) fn current(&mut self) -> Result<Theme, Error> {
        if let Some((checked, theme)) = self._loaded
            && checked.elapsed() < REFRESH_INTERVAL
        {
            return Ok(theme);
        }
        let theme = Self::_read(&self._path)?;
        self._loaded = Some((Instant::now(), theme));
        Ok(theme)
    }

    fn _locate() -> Result<PathBuf, Error> {
        if let Some(config) =
            env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
            && config.is_absolute()
        {
            return Ok(config.join(THEME_PATH));
        }
        let home = env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|home| home.is_absolute())
            .context(HomeSnafu)?;
        Ok(home.join(".config").join(THEME_PATH))
    }

    fn _read(path: &Path) -> Result<Theme, Error> {
        // root has no theme of its own, so sudo gets the plain colors
        let source = match fs::read_to_string(path) {
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(Theme::default());
            }
            source => source.context(ReadThemeSnafu { path })?,
        };
        let document: Document = toml::from_str(&source)
            .context(ParseThemeSnafu { path })?;
        Ok(document.theme)
    }
}
