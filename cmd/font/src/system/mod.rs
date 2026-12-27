mod error;

use error::{FailedSnafu, HomeSnafu, StartSnafu};
use snafu::{OptionExt, ResultExt, ensure};
use std::{env, path::PathBuf, process::Command};

pub use error::Error;

pub fn output(command: &mut Command) -> Result<Vec<u8>, Error> {
    let program =
        command.get_program().to_string_lossy().into_owned();
    let output =
        command.output().context(StartSnafu { program: &program })?;
    ensure!(
        output.status.success(),
        FailedSnafu {
            program,
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).trim(),
        }
    );
    Ok(output.stdout)
}

pub fn home() -> Result<PathBuf, Error> {
    env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .context(HomeSnafu)
}

// an unset or relative XDG variable falls back to its home default
pub fn xdg(variable: &str, fallback: &str) -> Result<PathBuf, Error> {
    let path = env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute());
    match path {
        Some(path) => Ok(path),
        None => Ok(home()?.join(fallback)),
    }
}
