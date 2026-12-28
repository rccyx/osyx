use super::{
    _enrolled, _finish, Activity, Outcome, Progress, Prompt, Scan,
    bus::DeviceProxy,
    error::{
        AlreadyEnrolledSnafu, CheckSnafu, DisconnectedSnafu,
        DuplicateSnafu, EndedSnafu, EnrollSnafu, EnrollStartSnafu,
        EnrollStopSnafu, Error, EventSnafu, FullSnafu, ScanSnafu,
        SubscribeSnafu, VerifyStartSnafu, VerifyStopSnafu,
    },
    owners,
};
use crate::finger::Finger;
use futures_util::{Stream, StreamExt, stream};
use snafu::{OptionExt, ResultExt, ensure};
use std::sync::mpsc::Sender;
use tokio::sync::oneshot;

#[cfg(test)]
#[path = "../../tests/unit/scan.rs"]
mod tests;

pub(super) struct Session<'a, 'bus> {
    pub device: &'a DeviceProxy<'bus>,
    pub cancel: &'a mut oneshot::Receiver<()>,
    pub progress: &'a Sender<Progress>,
    pub scan: Scan,
    pub user: &'a str,
}

enum Signal {
    Status { result: String, done: bool },
    Selected(Finger),
}

enum End {
    Done(String),
    Cancelled,
}

#[derive(Clone, Copy)]
struct Enrollment {
    finger: Finger,
    stages: Option<u32>,
}

#[derive(Clone, Copy)]
struct Start {
    activity: Activity,
    finger: Option<Finger>,
    stages: Option<u32>,
}

struct Signals<S> {
    events: S,
    progress: Progress,
}

const STAGE_PASSED: &str = "enroll-stage-passed";
const DUPLICATE: &str = "enroll-duplicate";

pub(super) async fn enroll(
    session: &mut Session<'_, '_>,
    fingers: &[Finger],
) -> Result<Outcome, Error> {
    let enrolled = _enrolled(session.device, session.user)
        .await
        .context(CheckSnafu)?;
    let pending = fingers
        .iter()
        .copied()
        .filter(|finger| !enrolled.contains(finger))
        .collect::<Vec<_>>();
    ensure!(!pending.is_empty(), AlreadyEnrolledSnafu);
    // the stage count only feeds the progress gauge, so a reader that
    // won't report it still enrolls, just without the gauge
    let stages = session
        .device
        .num_enroll_stages()
        .await
        .ok()
        .and_then(|stages| u32::try_from(stages).ok())
        .filter(|stages| *stages > 0);
    for &finger in &pending {
        if session.cancel.try_recv().is_ok() {
            return Ok(Outcome::Cancelled);
        }
        let end = _enroll(session, Enrollment { finger, stages })
            .await
            .context(EnrollSnafu { finger })?;
        let End::Done(status) = end else {
            return Ok(Outcome::Cancelled);
        };
        if status == DUPLICATE {
            let saved = owners::saved(session).await;
            return DuplicateSnafu { finger, saved }.fail();
        }
        _completed(status)?;
    }
    Ok(Outcome::Enrolled(pending.len()))
}

pub(super) async fn verify(
    session: &mut Session<'_, '_>,
    finger: Option<Finger>,
) -> Result<Outcome, Error> {
    let statuses = session
        .device
        .receive_verify_status()
        .await
        .context(SubscribeSnafu { signal: "verify" })?
        .map(|signal| {
            let args = signal.args()?;
            Ok(Signal::Status {
                result: args.result.to_owned(),
                done: args.done,
            })
        });
    let selected = session
        .device
        .receive_verify_finger_selected()
        .await
        .context(SubscribeSnafu {
            signal: "finger selection",
        })?
        .filter_map(|signal| async move {
            match signal.args() {
                Ok(args) => Finger::from_bus(args.finger_name)
                    .map(|finger| Ok(Signal::Selected(finger))),
                Err(error) => Some(Err(error)),
            }
        });
    let name = finger.map_or_else(|| "any".into(), Finger::bus_name);
    session
        .device
        .verify_start(&name)
        .await
        .context(VerifyStartSnafu)?;
    let progress = _progress(
        session,
        Start {
            activity: Activity::Verifying,
            finger,
            stages: None,
        },
    );
    let events = stream::select(statuses, selected);
    let end = _wait(session, Signals { events, progress }).await;
    let stop =
        session.device.verify_stop().await.context(VerifyStopSnafu);
    match _finish(end, stop)? {
        End::Done(status) => _verified(status),
        End::Cancelled => Ok(Outcome::Cancelled),
    }
}

async fn _enroll(
    session: &mut Session<'_, '_>,
    enrollment: Enrollment,
) -> Result<End, Error> {
    let Enrollment { finger, stages } = enrollment;
    let events = session
        .device
        .receive_enroll_status()
        .await
        .context(SubscribeSnafu { signal: "enroll" })?
        .map(|signal| {
            let args = signal.args()?;
            Ok(Signal::Status {
                result: args.result.to_owned(),
                done: args.done,
            })
        });
    session
        .device
        .enroll_start(&finger.bus_name())
        .await
        .context(EnrollStartSnafu)?;
    let progress = _progress(
        session,
        Start {
            activity: Activity::Enrolling,
            finger: Some(finger),
            stages,
        },
    );
    let end = _wait(session, Signals { events, progress }).await;
    let stop =
        session.device.enroll_stop().await.context(EnrollStopSnafu);
    _finish(end, stop)
}

async fn _wait(
    session: &mut Session<'_, '_>,
    signals: Signals<impl Stream<Item = zbus::Result<Signal>>>,
) -> Result<End, Error> {
    let Signals {
        events,
        mut progress,
    } = signals;
    // a closed channel means the TUI is gone, and the scan still has to
    // finish so the reader gets released
    let _sent = session.progress.send(progress);
    let mut events = std::pin::pin!(events);
    loop {
        let next = tokio::select! {
            biased;
            _ = &mut *session.cancel => return Ok(End::Cancelled),
            next = events.next() => next,
        };
        let signal = next.context(EndedSnafu)?.context(EventSnafu)?;
        if let Some(end) = _advance(&mut progress, signal) {
            return Ok(end);
        }
        let _sent = session.progress.send(progress);
    }
}

fn _advance(progress: &mut Progress, signal: Signal) -> Option<End> {
    match signal {
        Signal::Selected(finger) => progress.finger = Some(finger),
        Signal::Status { result, done: true } => {
            return Some(End::Done(result));
        }
        Signal::Status { result, .. } if result == STAGE_PASSED => {
            progress.accepted = progress.accepted.saturating_add(1);
            progress.prompt = Prompt::Accepted;
        }
        Signal::Status { result, .. } => {
            progress.prompt = _retry(&result);
        }
    }
    None
}

const fn _progress(
    session: &Session<'_, '_>,
    start: Start,
) -> Progress {
    let Start {
        activity,
        finger,
        stages,
    } = start;
    Progress {
        activity,
        finger,
        accepted: 0,
        stages,
        prompt: session.scan.prompt(),
    }
}

fn _completed(status: String) -> Result<(), Error> {
    match status.as_str() {
        "enroll-completed" => Ok(()),
        _ => Err(_failure(status)),
    }
}

fn _verified(status: String) -> Result<Outcome, Error> {
    match status.as_str() {
        "verify-match" => Ok(Outcome::Verified(true)),
        "verify-no-match" => Ok(Outcome::Verified(false)),
        _ => Err(_failure(status)),
    }
}

fn _failure(status: String) -> Error {
    match status.as_str() {
        "enroll-data-full" => FullSnafu.build(),
        "enroll-disconnected" | "verify-disconnected" => {
            DisconnectedSnafu.build()
        }
        _ => ScanSnafu { status }.build(),
    }
}

fn _retry(status: &str) -> Prompt {
    match status.split_once('-').map(|(_, code)| code) {
        Some("swipe-too-short") => Prompt::SwipeFull,
        Some("finger-not-centered") => Prompt::Center,
        Some("remove-and-retry") => Prompt::Lift,
        Some("too-fast") => Prompt::Slower,
        _ => Prompt::Retry,
    }
}
