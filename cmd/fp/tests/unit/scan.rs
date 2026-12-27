use super::{_advance, _completed, _failure, _retry, End, Signal};
use crate::{
    finger::{Digit, Finger, Hand},
    reader::{Activity, Error, Progress, Prompt},
};

const RIGHT_INDEX: Finger = Finger {
    hand: Hand::Right,
    digit: Digit::Index,
};

fn _progress() -> Progress {
    Progress {
        activity: Activity::Enrolling,
        finger: Some(RIGHT_INDEX),
        accepted: 0,
        stages: Some(12),
        prompt: Prompt::Place,
    }
}

#[test]
fn duplicate_scan_fails_enrollment_with_the_finger_named() {
    let failure = _completed(RIGHT_INDEX, "enroll-duplicate".into());
    assert!(matches!(
        failure,
        Err(Error::Duplicate { finger }) if finger == RIGHT_INDEX
    ));
}

#[test]
fn completed_status_finishes_enrollment() {
    assert!(
        _completed(RIGHT_INDEX, "enroll-completed".into()).is_ok()
    );
}

#[test]
fn full_reader_is_its_own_failure() {
    assert!(matches!(
        _failure("enroll-data-full".into()),
        Error::Full
    ));
}

#[test]
fn verify_disconnect_maps_to_disconnected() {
    assert!(matches!(
        _failure("verify-disconnected".into()),
        Error::Disconnected
    ));
}

#[test]
fn unknown_status_keeps_the_raw_text() {
    assert!(matches!(
        _failure("enroll-unknown-error".into()),
        Error::Scan { status } if status == "enroll-unknown-error"
    ));
}

#[test]
fn passed_stage_counts_a_scan_and_keeps_going() {
    let mut progress = _progress();
    let end = _advance(
        &mut progress,
        Signal::Status {
            result: "enroll-stage-passed".into(),
            done: false,
        },
    );
    assert!(end.is_none());
    assert_eq!(progress.accepted, 1);
}

#[test]
fn done_status_ends_the_scan_with_that_status() {
    let mut progress = _progress();
    let end = _advance(
        &mut progress,
        Signal::Status {
            result: "enroll-completed".into(),
            done: true,
        },
    );
    assert!(matches!(
        end,
        Some(End::Done(status)) if status == "enroll-completed"
    ));
}

#[test]
fn off_center_retry_tells_the_user_to_center() {
    assert_eq!(_retry("enroll-finger-not-centered"), Prompt::Center);
}

#[test]
fn passed_stage_switches_the_prompt_to_lift_and_rescan() {
    let mut progress = _progress();
    let _end = _advance(
        &mut progress,
        Signal::Status {
            result: "enroll-stage-passed".into(),
            done: false,
        },
    );
    assert_eq!(progress.prompt, Prompt::Accepted);
}
