use super::{
    Capture, State,
    error::{
        DisconnectedSnafu, DispatchSnafu, Error, FlushSnafu,
        PollSnafu, ReadSnafu, TimeoutSnafu,
    },
};
use nix::{
    errno::Errno,
    poll::{PollFd, PollFlags, poll},
};
use snafu::{IntoError, ResultExt, ensure};
use std::{
    io,
    os::fd::AsFd,
    sync::atomic::Ordering,
    time::{Duration, Instant},
};
use wayland_client::backend::{ReadEventsGuard, WaylandError};

#[derive(Clone, Copy)]
pub struct Wait {
    pub check: fn(&State) -> bool,
    pub timeout: Option<Duration>,
}

// a stop request ends the wait with false so callers can wind down
pub fn until(
    capture: &mut Capture<'_>,
    wait: Wait,
) -> Result<bool, Error> {
    let Wait { check, timeout } = wait;
    let started = Instant::now();
    loop {
        capture
            ._queue
            .dispatch_pending(&mut capture._state)
            .context(DispatchSnafu)?;
        ensure!(!capture._state.removed, DisconnectedSnafu);
        // a failed frame ends the wait, a ready one stays for check
        capture
            ._state
            .outcome
            .take_if(|outcome| outcome.is_err())
            .transpose()?;
        if check(&capture._state) {
            return Ok(true);
        }
        if capture._stop.load(Ordering::Relaxed) {
            return Ok(false);
        }
        ensure!(
            timeout.is_none_or(|timeout| started.elapsed() < timeout),
            TimeoutSnafu
        );
        _read(capture)?;
    }
}

fn _read(capture: &Capture<'_>) -> Result<(), Error> {
    capture._queue.flush().context(FlushSnafu)?;
    let Some(guard) = capture._queue.prepare_read() else {
        return Ok(());
    };
    let mut fds =
        [PollFd::new(capture._connection.as_fd(), PollFlags::POLLIN)];
    match poll(&mut fds, 100u16) {
        Ok(0) | Err(Errno::EINTR) => Ok(()),
        Ok(_) => _events(guard),
        Err(error) => Err(PollSnafu.into_error(error)),
    }
}

fn _events(guard: ReadEventsGuard) -> Result<(), Error> {
    match guard.read() {
        Ok(_) => Ok(()),
        // another reader drained the socket first
        Err(WaylandError::Io(error))
            if error.kind() == io::ErrorKind::WouldBlock =>
        {
            Ok(())
        }
        Err(error) => Err(ReadSnafu.into_error(error)),
    }
}
