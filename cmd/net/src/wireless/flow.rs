use snafu::{IntoError, ResultExt, Snafu};
use std::{future::Future, io, time::Duration};
use tokio::{sync::oneshot, time::error::Elapsed};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("operation canceled"))]
    Canceled,

    #[snafu(display(
        "stopped waiting for the {step}, it may still run"
    ))]
    Abandoned { step: &'static str },

    #[snafu(display("connection interrupted"))]
    Interrupted,

    #[snafu(display("can't listen for Ctrl-C"))]
    Signal { source: io::Error },

    #[snafu(display("{step} timed out"))]
    TimedOut { step: &'static str, source: Elapsed },

    #[snafu(display("{step} timed out, check the refreshed state"))]
    Unconfirmed { step: &'static str, source: Elapsed },
}

#[derive(Clone, Copy)]
pub(super) struct Limit {
    pub step: &'static str,
    pub duration: Duration,
}

pub(super) const CHECK: Limit = Limit {
    step: "wireless interface check",
    duration: Duration::from_secs(4),
};

pub(super) const MUTATION: Limit = Limit {
    step: "operation",
    duration: Duration::from_secs(12),
};

pub(super) const CONNECT: Limit = Limit {
    step: "connection",
    duration: Duration::from_mins(2),
};

impl Error {
    pub const fn canceled(&self) -> bool {
        matches!(self, Self::Canceled | Self::Abandoned { .. })
    }
}

pub(super) async fn cancellable<T, E>(
    cancel: &mut oneshot::Receiver<()>,
    wait: impl Future<Output = Result<T, E>>,
) -> Result<T, E>
where
    E: From<Error>,
{
    tokio::select! {
        biased;
        _ = cancel => Err(Error::Canceled.into()),
        result = wait => result,
    }
}

// a read that runs out of time failed, nothing changed
pub(super) async fn within<T, E>(
    limit: Limit,
    wait: impl Future<Output = Result<T, E>>,
) -> Result<T, E>
where
    E: From<Error>,
{
    tokio::time::timeout(limit.duration, wait)
        .await
        .context(TimedOutSnafu { step: limit.step })
        .map_err(E::from)?
}

// a mutation that runs out of time may still land on the daemon side,
// so the caller is told to look instead of being told it failed
pub(super) async fn unconfirmed<T, E>(
    limit: Limit,
    wait: impl Future<Output = Result<T, E>>,
) -> Result<T, E>
where
    E: From<Error>,
{
    tokio::time::timeout(limit.duration, wait)
        .await
        .context(UnconfirmedSnafu { step: limit.step })
        .map_err(E::from)?
}

pub(super) async fn attended<T, E>(
    cancel: &mut oneshot::Receiver<()>,
    wait: impl Future<Output = Result<T, E>>,
) -> Result<T, E>
where
    E: From<Error>,
{
    tokio::select! {
        biased;
        _ = cancel => Err(Error::Canceled.into()),
        signal = tokio::signal::ctrl_c() => Err(_interrupted(signal).into()),
        result = within(CONNECT, wait) => result,
    }
}

fn _interrupted(signal: io::Result<()>) -> Error {
    match signal {
        Ok(()) => Error::Interrupted,
        Err(source) => SignalSnafu.into_error(source),
    }
}
