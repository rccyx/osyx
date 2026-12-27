mod error;

pub use error::Error;

use error::{
    ClockSnafu, CreateSnafu, ExistsSnafu, HomeSnafu, ParseSnafu,
    ReadSnafu, RelativeSnafu, TimestampSnafu,
};
use serde::Deserialize;
use snafu::{IntoError, OptionExt, ResultExt, ensure};
use std::{
    env, fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};
use time::{OffsetDateTime, macros::format_description};

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    output_dir: Option<String>,
}

pub fn destination() -> Result<PathBuf, Error> {
    let home = PathBuf::from(env::var_os("HOME").context(HomeSnafu)?);
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home.join(".config"));
    let output = _load(&config.join("record/config.toml"), &home)?;
    fs::create_dir_all(&output)
        .context(CreateSnafu { path: &output })?;
    let now = OffsetDateTime::now_local().context(ClockSnafu)?;
    let date = now
        .format(format_description!(
            "[year]-[month]-[day]_[hour]-[minute]-[second]"
        ))
        .context(TimestampSnafu)?;
    let path = output.join(format!("recording-{date}.mp4"));
    ensure!(!path.exists(), ExistsSnafu { path });
    Ok(path)
}

fn _load(path: &Path, home: &Path) -> Result<PathBuf, Error> {
    let config = match fs::read_to_string(path) {
        Ok(text) => toml::from_str::<Config>(&text)
            .context(ParseSnafu { path })?,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            Config::default()
        }
        Err(error) => {
            return Err(ReadSnafu { path }.into_error(error));
        }
    };
    let Some(value) = config.output_dir else {
        return Ok(home.join("recordings"));
    };
    if value == "~" {
        return Ok(home.to_path_buf());
    }
    if let Some(relative) = value.strip_prefix("~/") {
        return Ok(home.join(relative.trim_start_matches('/')));
    }
    let directory = PathBuf::from(&value);
    ensure!(directory.is_absolute(), RelativeSnafu { value });
    Ok(directory)
}

#[cfg(test)]
#[path = "../../tests/unit/config.rs"]
mod tests;
