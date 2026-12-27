mod error;

use error::{
    ApplySnafu, DaemonSnafu, FailedSnafu, NotFileSnafu, OpenSnafu,
    StartSnafu,
};
use snafu::{ResultExt, ensure};
use std::{path::Path, process::Command};

pub use error::Error;

// grows from a random point over two seconds, the old waypaper settings
const TRANSITION: [&str; 11] = [
    "--transition-type",
    "any",
    "--transition-duration",
    "2",
    "--transition-fps",
    "60",
    "--transition-step",
    "90",
    "--transition-angle",
    "0",
    "--",
];

pub fn apply(file: &Path) -> Result<(), Error> {
    let file =
        file.canonicalize().context(OpenSnafu { path: file })?;
    ensure!(file.is_file(), NotFileSnafu { path: &file });
    _run(Command::new("swww").arg("query")).context(DaemonSnafu)?;
    _run(Command::new("swww").arg("img").args(TRANSITION).arg(&file))
        .context(ApplySnafu { path: &file })
}

fn _run(command: &mut Command) -> Result<(), Error> {
    let output = command.output().context(StartSnafu)?;
    ensure!(
        output.status.success(),
        FailedSnafu {
            stderr: String::from_utf8_lossy(&output.stderr).trim(),
        }
    );
    Ok(())
}
