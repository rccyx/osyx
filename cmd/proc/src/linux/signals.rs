use super::error::{
    Error, HandleSnafu, PidSnafu, ProtectedSnafu, SignalSnafu,
};
use crate::{Action, Identity};
use rustix::process::{
    Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{path::Path, process};

/// Sends `action` to the process, after checking it's still the
/// same process that was selected.
///
/// # Errors
///
/// Fails for PID 1 and proc itself, when the process is gone or was
/// replaced, or when the kernel refuses the signal.
pub fn signal(id: Identity, action: Action) -> Result<(), Error> {
    let pid = id.pid;
    ensure!(pid > 1 && pid != process::id(), ProtectedSnafu { pid });
    let raw = i32::try_from(pid).ok().and_then(Pid::from_raw);
    let handle = raw.context(PidSnafu { pid })?;
    let path = Path::new("/proc").join(pid.to_string());
    let fd = pidfd_open(handle, PidfdFlags::empty())
        .context(HandleSnafu { pid })?;
    // confirm the selected generation only after holding the handle
    super::_verify(&path, id)?;
    let signal = match action {
        Action::Terminate => Signal::TERM,
        Action::Kill => Signal::KILL,
        Action::Pause => Signal::STOP,
        Action::Resume => Signal::CONT,
    };
    pidfd_send_signal(&fd, signal)
        .context(SignalSnafu { action, pid })
}
