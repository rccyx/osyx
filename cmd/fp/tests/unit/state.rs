use super::{Action, State};
use crate::{
    finger::{Digit, FINGERS, Finger, Hand},
    reader::{Reader, Scan},
};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use zbus::OwnedObjectPath;

type Outcome = Result<(), Box<dyn std::error::Error>>;

const RIGHT_INDEX: Finger = Finger {
    hand: Hand::Right,
    digit: Digit::Index,
};

fn _state(
    enrolled: Vec<Finger>,
    selected: Finger,
) -> Result<State, Box<dyn std::error::Error>> {
    let reader = Reader {
        path: OwnedObjectPath::try_from(
            "/net/reactivated/Fprint/Device/0",
        )?,
        name: "Goodix MOC Fingerprint Sensor".into(),
        scan: Scan::Press,
        enrolled: Ok(enrolled),
    };
    let selected = FINGERS
        .iter()
        .position(|finger| *finger == selected)
        .ok_or("finger missing from FINGERS")?;
    Ok(State {
        readers: vec![reader],
        selected,
        ..State::default()
    })
}

fn _press(state: &mut State, code: KeyCode) -> Action {
    state.key(KeyEvent::new(code, KeyModifiers::NONE))
}

#[test]
fn enter_on_an_empty_finger_requests_enrollment() -> Outcome {
    let middle = Finger {
        hand: Hand::Right,
        digit: Digit::Middle,
    };
    let mut state = _state(vec![RIGHT_INDEX], middle)?;
    let action = _press(&mut state, KeyCode::Enter);
    assert!(matches!(action, Action::Work(_)));
    Ok(())
}

#[test]
fn enter_on_an_enrolled_finger_points_to_verify() -> Outcome {
    let mut state = _state(vec![RIGHT_INDEX], RIGHT_INDEX)?;
    let action = _press(&mut state, KeyCode::Enter);
    assert!(matches!(action, Action::Continue));
    assert_eq!(
        state.status,
        "Right index is already enrolled. Press v to verify it."
    );
    Ok(())
}

#[test]
fn verify_on_an_enrolled_finger_requests_a_scan() -> Outcome {
    let mut state = _state(vec![RIGHT_INDEX], RIGHT_INDEX)?;
    let action = _press(&mut state, KeyCode::Char('v'));
    assert!(matches!(action, Action::Work(_)));
    Ok(())
}

#[test]
fn verify_any_without_prints_is_refused() -> Outcome {
    let mut state = _state(Vec::new(), RIGHT_INDEX)?;
    let action = _press(&mut state, KeyCode::Char('a'));
    assert!(matches!(action, Action::Continue));
    assert!(state.error);
    Ok(())
}

#[test]
fn backspace_on_an_enrolled_finger_asks_before_removing() -> Outcome {
    let mut state = _state(vec![RIGHT_INDEX], RIGHT_INDEX)?;
    let action = _press(&mut state, KeyCode::Backspace);
    assert!(matches!(action, Action::Continue));
    assert_eq!(state.review, Some(RIGHT_INDEX));
    Ok(())
}

#[test]
fn confirming_a_removal_requests_it() -> Outcome {
    let mut state = _state(vec![RIGHT_INDEX], RIGHT_INDEX)?;
    let _review = _press(&mut state, KeyCode::Backspace);
    let action = _press(&mut state, KeyCode::Enter);
    assert!(matches!(action, Action::Work(_)));
    assert_eq!(state.review, None);
    Ok(())
}
