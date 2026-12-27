use error::{SignalSnafu, SilentSnafu, SpawnSnafu};
use snafu::{OptionExt, ResultExt, ensure};
use std::{path::Path, process::Command};

pub use error::Error;
pub use report::{Report, Status};

mod error;
mod report;

pub struct Probe<'a> {
    pub device: &'a Path,
    pub elevated: bool,
}

// sudo runs non-interactively here, the TUI already cached the
// credential before asking for an elevated reading
pub fn read(probe: &Probe<'_>) -> Result<Report, Error> {
    let mut command = if probe.elevated {
        let mut command = Command::new("sudo");
        command.args(["--non-interactive", "smartctl"]);
        command
    } else {
        Command::new("smartctl")
    };
    let output = command
        .args(["--json", "--all", "--nocheck=standby"])
        .arg(probe.device)
        .output()
        .context(SpawnSnafu)?;
    let code = output.status.code().context(SignalSnafu)?;
    ensure!(
        !output.stdout.is_empty(),
        SilentSnafu {
            stderr: String::from_utf8_lossy(&output.stderr).trim(),
        }
    );
    report::parse(&output.stdout, code)
}
