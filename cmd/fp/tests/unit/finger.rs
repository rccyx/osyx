use super::{Digit, FINGERS, Finger, Hand};

#[test]
fn every_finger_survives_a_bus_name_round_trip() {
    for finger in FINGERS {
        assert_eq!(
            Finger::from_bus(&finger.bus_name()),
            Some(finger)
        );
    }
}

#[test]
fn thumb_bus_name_has_no_finger_suffix() {
    let thumb = Finger {
        hand: Hand::Left,
        digit: Digit::Thumb,
    };
    assert_eq!(thumb.bus_name(), "left-thumb");
}

#[test]
fn middle_bus_name_matches_fprintd() {
    let middle = Finger {
        hand: Hand::Right,
        digit: Digit::Middle,
    };
    assert_eq!(middle.bus_name(), "right-middle-finger");
}

#[test]
fn unknown_bus_name_has_no_finger() {
    assert_eq!(Finger::from_bus("left-pinky-finger"), None);
}
