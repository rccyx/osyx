use super::status::{self, Peer, Reports};
use crate::INTERFACE;
use snafu::{ResultExt, Snafu, ensure};
use std::{
    io,
    path::Path,
    process::{Command, ExitStatus, Stdio},
    string::FromUtf8Error,
};

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(display("can't run {program}"))]
    Spawn {
        program: &'static str,
        source: io::Error,
    },

    #[snafu(display("{program} failed ({status}): {stderr}"))]
    Failed {
        program: &'static str,
        status: ExitStatus,
        stderr: String,
    },

    #[snafu(display("wg printed non-UTF-8 output"))]
    Encoding { source: FromUtf8Error },

    #[snafu(transparent)]
    Status { source: status::Error },
}

// absolute paths: these run as root and must not follow the caller's PATH
const WG: &str = "/usr/bin/wg";

const WG_QUICK: &str = "/usr/bin/wg-quick";

pub fn active() -> Result<bool, Error> {
    let interfaces = _wg(&["show", "interfaces"])?;
    Ok(interfaces.split_whitespace().any(|name| name == INTERFACE))
}

pub fn check(config: &Path) -> Result<(), Error> {
    _quick("strip", config)
}

pub fn up(config: &Path) -> Result<(), Error> {
    _quick("up", config)
}

pub fn down(config: &Path) -> Result<(), Error> {
    _quick("down", config)
}

pub fn report() -> Result<Vec<Peer>, Error> {
    Ok(status::parse(&Reports {
        endpoints: _wg(&["show", INTERFACE, "endpoints"])?,
        handshakes: _wg(&["show", INTERFACE, "latest-handshakes"])?,
        transfer: _wg(&["show", INTERFACE, "transfer"])?,
    })?)
}

fn _quick(action: &str, config: &Path) -> Result<(), Error> {
    let output = Command::new(WG_QUICK)
        .arg(action)
        .arg(config)
        .stdout(Stdio::null())
        .output()
        .context(SpawnSnafu {
            program: "wg-quick",
        })?;
    _succeeded("wg-quick", &output)?;
    Ok(())
}

fn _wg(args: &[&str]) -> Result<String, Error> {
    let output = Command::new(WG)
        .args(args)
        .output()
        .context(SpawnSnafu { program: "wg" })?;
    _succeeded("wg", &output)?;
    String::from_utf8(output.stdout).context(EncodingSnafu)
}

fn _succeeded(
    program: &'static str,
    output: &std::process::Output,
) -> Result<(), Error> {
    ensure!(
        output.status.success(),
        FailedSnafu {
            program,
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).trim(),
        }
    );
    Ok(())
}
