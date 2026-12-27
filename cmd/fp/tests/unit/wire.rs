use super::wire::{self, Line};
use crate::{
    finger::{Digit, Finger, Hand},
    reader::{Activity, Outcome, Progress, Prompt},
};

type Checked = Result<(), Box<dyn std::error::Error>>;

const RIGHT_MIDDLE: Finger = Finger {
    hand: Hand::Right,
    digit: Digit::Middle,
};

#[test]
fn enrollment_progress_survives_the_pipe() -> Checked {
    let sent = Progress {
        activity: Activity::Enrolling,
        finger: Some(RIGHT_MIDDLE),
        accepted: 7,
        stages: Some(12),
        prompt: Prompt::Accepted,
    };
    let Some(Line::Progress(received)) =
        wire::decode(&wire::progress(&sent))
    else {
        return Err("progress line didn't decode".into());
    };
    assert_eq!(received.finger, Some(RIGHT_MIDDLE));
    assert_eq!(received.accepted, 7);
    assert_eq!(received.stages, Some(12));
    assert_eq!(received.prompt, Prompt::Accepted);
    Ok(())
}

#[test]
fn progress_without_finger_or_stage_count_survives_the_pipe()
-> Checked {
    let sent = Progress {
        activity: Activity::Verifying,
        finger: None,
        accepted: 0,
        stages: None,
        prompt: Prompt::Swipe,
    };
    let Some(Line::Progress(received)) =
        wire::decode(&wire::progress(&sent))
    else {
        return Err("progress line didn't decode".into());
    };
    assert_eq!(received.finger, None);
    assert_eq!(received.stages, None);
    Ok(())
}

#[test]
fn removal_outcome_names_the_finger() {
    let line = wire::outcome(&Outcome::Removed(RIGHT_MIDDLE));
    assert!(matches!(
        wire::decode(&line),
        Some(Line::Outcome(Outcome::Removed(finger)))
            if finger == RIGHT_MIDDLE
    ));
}

#[test]
fn enrolled_count_survives_the_pipe() {
    let line = wire::outcome(&Outcome::Enrolled(3));
    assert!(matches!(
        wire::decode(&line),
        Some(Line::Outcome(Outcome::Enrolled(3)))
    ));
}

#[test]
fn unknown_finger_in_a_removal_is_rejected() {
    assert!(wire::decode("removed right-pinky-finger").is_none());
}

#[test]
fn trailing_words_are_rejected() {
    assert!(wire::decode("cancelled now").is_none());
}
