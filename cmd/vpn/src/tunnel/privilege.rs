use crate::profile::Name;
use nix::unistd::geteuid;
use serde::de::DeserializeOwned;
use snafu::{OptionExt, ResultExt, Snafu, ensure};
use std::{
    env, io,
    io::Write,
    process::{ChildStdin, Command, ExitStatus, Stdio},
    thread,
};

pub(super) struct Call<'a> {
    pub action: &'static str,
    pub name: Option<&'a Name>,
    pub input: Option<&'a [u8]>,
}

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(display("can't run sudo"))]
    Sudo { source: io::Error },

    #[snafu(display("sudo authentication failed ({status})"))]
    Denied { status: ExitStatus },

    #[snafu(display("can't locate the vpn executable"))]
    Executable { source: io::Error },

    #[snafu(display("can't start the privileged vpn process"))]
    Spawn { source: io::Error },

    #[snafu(display("privileged vpn process has no stdin pipe"))]
    Pipe,

    #[snafu(display("can't wait for the privileged vpn process"))]
    Wait { source: io::Error },

    #[snafu(display(
        "can't send the profile to the privileged process"
    ))]
    Feed { source: io::Error },

    #[snafu(display("privileged input writer panicked"))]
    Panicked,

    #[snafu(display(
        "privileged operation failed ({status}): {stderr}"
    ))]
    Failed { status: ExitStatus, stderr: String },

    #[snafu(display("privileged vpn process sent an invalid reply"))]
    Reply { source: serde_json::Error },
}

pub fn authenticate() -> Result<(), Error> {
    if geteuid().is_root() {
        return Ok(());
    }
    let status =
        Command::new("sudo").arg("-v").status().context(SudoSnafu)?;
    ensure!(status.success(), DeniedSnafu { status });
    Ok(())
}

// sudo -n fails instead of prompting, so this only passes while the
// credential is cached and no terminal is needed
pub fn authenticated() -> bool {
    geteuid().is_root()
        || Command::new("sudo")
            .args(["-n", "-v"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
}

impl Call<'_> {
    pub const fn bare(action: &'static str) -> Self {
        Self {
            action,
            name: None,
            input: None,
        }
    }
}

pub(super) fn invoke<R: DeserializeOwned>(
    call: &Call<'_>,
) -> Result<R, Error> {
    let mut child = _command(call)?
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context(SpawnSnafu)?;
    let stdin = child.stdin.take().context(PipeSnafu)?;
    let input = call.input;
    let (output, written) = thread::scope(|scope| {
        let writer = scope.spawn(move || _feed(stdin, input));
        (child.wait_with_output(), writer.join())
    });
    let output = output.context(WaitSnafu)?;
    // the child's own failure explains a broken input pipe
    ensure!(
        output.status.success(),
        FailedSnafu {
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).trim(),
        }
    );
    written
        .map_err(|_| PanickedSnafu.build())?
        .context(FeedSnafu)?;
    serde_json::from_slice(&output.stdout).context(ReplySnafu)
}

fn _command(call: &Call<'_>) -> Result<Command, Error> {
    let executable = env::current_exe().context(ExecutableSnafu)?;
    let mut command = if geteuid().is_root() {
        Command::new(&executable)
    } else {
        // -n: the TUI authenticates up front, a prompt here would hang
        let mut sudo = Command::new("sudo");
        sudo.args(["-n", "--"]).arg(&executable);
        sudo
    };
    command.args(["__root", call.action]);
    if let Some(name) = call.name {
        command.arg(name.as_str());
    }
    Ok(command)
}

fn _feed(
    mut stdin: ChildStdin,
    input: Option<&[u8]>,
) -> io::Result<()> {
    input.map_or(Ok(()), |bytes| stdin.write_all(bytes))
}
