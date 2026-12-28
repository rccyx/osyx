use super::{_describe, Owner};
use crate::finger::{Digit, Finger, Hand};

fn _owner(name: &str, digit: Digit) -> Owner {
    Owner {
        name: name.into(),
        fingers: vec![Finger {
            hand: Hand::Right,
            digit,
        }],
    }
}

#[test]
fn own_print_is_named_without_a_command() {
    let text = _describe("ana", &[_owner("ana", Digit::Index)]);
    assert_eq!(text, "Saved now: Right index (ana)");
}

#[test]
fn another_account_comes_with_the_command_to_clear_it() {
    let owners =
        [_owner("ana", Digit::Index), _owner("root", Digit::Middle)];
    let text = _describe("ana", &owners);
    assert!(text.contains("Right middle (root)"));
    assert!(text.ends_with("sudo fprintd-delete root"));
}
