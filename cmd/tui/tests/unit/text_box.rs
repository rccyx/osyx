use super::TextBox;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn _press(text: &mut TextBox, code: KeyCode) -> bool {
    text.key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn _control(text: &mut TextBox, code: KeyCode) -> bool {
    text.key(KeyEvent::new(code, KeyModifiers::CONTROL))
}

#[test]
fn a_typo_in_the_middle_gets_fixed() {
    let mut text = TextBox::new("/home/isos".into());
    for _ in 0..4 {
        assert!(!_press(&mut text, KeyCode::Left));
    }
    text.paste("me/");
    assert_eq!(text.value(), "/home/me/isos");
    assert_eq!(text.shown(), "/home/me/▏isos");
}

#[test]
fn deleting_works_on_both_sides_of_the_cursor() {
    let mut text = TextBox::new("abcd".into());
    _press(&mut text, KeyCode::Left);
    _press(&mut text, KeyCode::Left);
    assert!(_press(&mut text, KeyCode::Backspace));
    assert!(_press(&mut text, KeyCode::Delete));
    assert_eq!(text.shown(), "a▏d");
}

#[test]
fn the_ends_change_nothing() {
    let mut text = TextBox::new("ab".into());
    assert!(!_press(&mut text, KeyCode::Right));
    assert!(!_press(&mut text, KeyCode::Delete));
    _press(&mut text, KeyCode::Home);
    assert!(!_press(&mut text, KeyCode::Left));
    assert!(!_press(&mut text, KeyCode::Backspace));
    assert_eq!(text.shown(), "▏ab");
    _press(&mut text, KeyCode::End);
    assert_eq!(text.shown(), "ab▏");
}

#[test]
fn control_jumps_over_words() {
    let mut text = TextBox::new("~/isos/debian 13.iso".into());
    _control(&mut text, KeyCode::Left);
    assert_eq!(text.shown(), "~/isos/debian 13.▏iso");
    _control(&mut text, KeyCode::Left);
    _control(&mut text, KeyCode::Left);
    assert_eq!(text.shown(), "~/isos/▏debian 13.iso");
    _control(&mut text, KeyCode::Right);
    assert_eq!(text.shown(), "~/isos/debian▏ 13.iso");
}

#[test]
fn letters_wider_than_a_byte_stay_whole() {
    let mut text = TextBox::new("né日".into());
    _press(&mut text, KeyCode::Left);
    _press(&mut text, KeyCode::Backspace);
    assert_eq!(text.shown(), "n▏日");
}

#[test]
fn shortcuts_are_not_typed() {
    let mut text = TextBox::new("ab".into());
    assert!(!_control(&mut text, KeyCode::Char('k')));
    assert!(_control(&mut text, KeyCode::Char('u')));
    assert_eq!(text.value(), "");
}
