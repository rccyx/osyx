use super::{DIGIT_TIMEOUT, Form, Intent, Stroke};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers,
};
use std::time::{Duration, Instant};

#[test]
fn wheels_adjust_and_wrap_each_unit_independently() {
    let mut form = Form::new(Intent::Add, 0);
    let at = Instant::now();
    form.key(press(KeyCode::Left, at));
    for key in [
        KeyCode::Down,
        KeyCode::Right,
        KeyCode::Down,
        KeyCode::Right,
        KeyCode::Up,
    ] {
        form.key(press(key, at));
    }
    assert_eq!(form.delay.seconds(), 3_779);
    form.key(press(KeyCode::Down, at));
    assert_eq!(form.delay.seconds(), 3_720);
    form.key(press(KeyCode::Left, at));
    form.key(press(KeyCode::Up, at));
    assert_eq!(form.delay.seconds(), 3_660);
}

#[test]
fn digits_commit_after_inactivity() {
    let mut form = Form::new(Intent::Add, 0);
    let at = Instant::now();
    let next = at + Duration::from_millis(400);

    form.key(press(KeyCode::Char('4'), at));
    form.key(press(KeyCode::Char('5'), next));
    form.tick(at + DIGIT_TIMEOUT);
    assert_eq!(form.delay.seconds(), 60);
    form.tick(next + DIGIT_TIMEOUT);
    assert_eq!(form.delay.seconds(), 45 * 60);

    form.key(press(KeyCode::Char('9'), next + DIGIT_TIMEOUT));
    form.key(press(KeyCode::Char('2'), next + DIGIT_TIMEOUT * 2));
    assert_eq!(form.delay.seconds(), 9 * 60);
    form.tick(next + DIGIT_TIMEOUT * 3);
    assert_eq!(form.delay.seconds(), 2 * 60);
}

#[test]
fn arrows_and_enter_commit_to_the_current_wheel() {
    let mut form = Form::new(Intent::Add, 0);
    let at = Instant::now();
    for code in [
        KeyCode::Char('4'),
        KeyCode::Char('4'),
        KeyCode::Down,
        KeyCode::Left,
        KeyCode::Char('2'),
        KeyCode::Char('2'),
        KeyCode::Right,
        KeyCode::Right,
        KeyCode::Char('5'),
        KeyCode::Char('2'),
    ] {
        form.key(press(code, at));
    }
    assert!(!form.advance());
    assert_eq!(form.delay.seconds(), 22 * 3_600 + 45 * 60 + 52);

    form.key(press(KeyCode::Char('9'), at));
    assert_eq!(form.message, "9");
}

#[test]
fn rolling_digits_use_the_longest_valid_suffix() {
    let at = Instant::now();
    for (code, digits, seconds) in [
        (None, "4545487859", 59 * 60),
        (None, "4545487887", 7 * 60),
        (None, "00", 0),
        (None, "09", 9 * 60),
        (None, "60", 0),
        (Some(KeyCode::Left), "23", 23 * 3_600 + 60),
        (Some(KeyCode::Left), "24", 4 * 3_600 + 60),
        (Some(KeyCode::Right), "59", 119),
        (Some(KeyCode::Right), "99", 69),
    ] {
        let mut form = Form::new(Intent::Add, 0);
        if let Some(code) = code {
            form.key(press(code, at));
        }
        for ch in digits.chars() {
            form.key(press(KeyCode::Char(ch), at));
        }
        form.tick(at + DIGIT_TIMEOUT);
        assert_eq!(form.delay.seconds(), seconds, "{digits}");
    }
}

#[test]
fn repeats_do_not_append_digits_and_backspace_clears_entry() {
    let mut form = Form::new(Intent::Add, 0);
    let at = Instant::now();
    form.key(press(KeyCode::Char('4'), at));
    let mut repeat = press(KeyCode::Char('4'), at);
    repeat.event.kind = KeyEventKind::Repeat;
    form.key(repeat);
    form.tick(at + DIGIT_TIMEOUT);
    assert_eq!(form.delay.seconds(), 4 * 60);

    form.key(press(KeyCode::Char('1'), at + DIGIT_TIMEOUT));
    form.key(press(KeyCode::Backspace, at + DIGIT_TIMEOUT));
    form.tick(at + DIGIT_TIMEOUT * 2);
    assert_eq!(form.delay.seconds(), 4 * 60);
}

fn press(code: KeyCode, at: Instant) -> Stroke {
    Stroke {
        event: KeyEvent::new(code, KeyModifiers::NONE),
        at,
    }
}
