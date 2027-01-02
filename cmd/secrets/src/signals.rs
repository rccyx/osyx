use crate::error::{InterruptedSnafu, Result, SignalsSnafu};
use nix::sys::{
    signal::{SigSet, Signal},
    signalfd::{SfdFlags, SignalFd},
};
use snafu::{ResultExt, ensure};

// holds Ctrl+C back, so .gpg-id is always put back before the program ends.
// git and gpg inherit that, so neither stops halfway
pub struct Signals {
    _set: SigSet,
    _pending: SignalFd,
}

impl Signals {
    pub fn hold() -> Result<Self> {
        let set: SigSet =
            [Signal::SIGINT, Signal::SIGTERM, Signal::SIGHUP]
                .into_iter()
                .collect();
        let pending = SignalFd::with_flags(
            &set,
            SfdFlags::SFD_NONBLOCK | SfdFlags::SFD_CLOEXEC,
        )
        .context(SignalsSnafu)?;
        set.thread_block().context(SignalsSnafu)?;
        Ok(Self {
            _set: set,
            _pending: pending,
        })
    }

    pub fn check(&self) -> Result<()> {
        let signal =
            self._pending.read_signal().context(SignalsSnafu)?;
        ensure!(signal.is_none(), InterruptedSnafu);
        Ok(())
    }
}

impl Drop for Signals {
    fn drop(&mut self) {
        // it only fails for an invalid argument, and this one worked before
        let _released = self._set.thread_unblock();
    }
}
