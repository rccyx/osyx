use super::{
    Error,
    error::{AskSnafu, RefusedSnafu},
};
use snafu::{ResultExt, ensure};
use std::process::{self, Command};

const OPEN_DEVICE: &str = "org.freedesktop.udisks2.open-device";

// udisks only hands over a whole drive after a password or a fingerprint.
// polkit asks for it in the terminal and remembers it for a few minutes
pub fn ask() -> Result<(), Error> {
    let status = Command::new("pkcheck")
        .args(["--action-id", OPEN_DEVICE])
        .args(["--allow-user-interaction", "--enable-internal-agent"])
        .args(["--process", &process::id().to_string()])
        .status()
        .context(AskSnafu)?;
    ensure!(status.success(), RefusedSnafu);
    Ok(())
}
