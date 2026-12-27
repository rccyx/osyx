use super::error::{
    Error, ExitSnafu, SpawnSnafu, TextSnafu, TimeoutSnafu,
};
use snafu::ResultExt;
use std::{io::ErrorKind, process::Output, time::Duration};
use tokio::{process::Command, time::timeout};

#[derive(Clone, Copy)]
pub(super) struct Invocation<'a> {
    pub program: &'static str,
    pub args: &'a [&'a str],
    pub limit: Duration,
}

pub(super) const LIMIT: Duration = Duration::from_secs(2);

pub(super) async fn output(
    invocation: Invocation<'_>,
) -> Result<Output, Error> {
    let Invocation {
        program,
        args,
        limit,
    } = invocation;
    // parsers below read the C locale's wording and number format
    let run = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .kill_on_drop(true)
        .output();
    timeout(limit, run)
        .await
        .context(TimeoutSnafu { program })?
        .context(SpawnSnafu { program })
}

pub(super) async fn stdout(
    invocation: Invocation<'_>,
) -> Result<Vec<u8>, Error> {
    let output = output(invocation).await?;
    if !output.status.success() {
        return Err(exited(invocation.program, &output));
    }
    Ok(output.stdout)
}

pub(super) fn exited(
    program: &'static str,
    output: &Output,
) -> Error {
    ExitSnafu {
        program,
        status: output.status,
        stderr: String::from_utf8_lossy(&output.stderr).trim(),
    }
    .build()
}

pub(super) fn text<'a>(
    bytes: &'a [u8],
    what: &'static str,
) -> Result<&'a str, Error> {
    std::str::from_utf8(bytes).context(TextSnafu { what })
}

// iw, getent and avahi-browse are optional, a system without them just
// shows fewer readings
pub(super) fn uninstalled(error: &Error) -> bool {
    matches!(
        error,
        Error::Spawn { source, .. } if source.kind() == ErrorKind::NotFound
    )
}
