use ratatui::crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers,
};
use std::{io, time::Duration};

pub fn poll_event(timeout: Duration) -> io::Result<Option<Event>> {
    if !event::poll(timeout)? {
        return Ok(None);
    }
    event::read().map(Some)
}

pub fn poll_press(timeout: Duration) -> io::Result<Option<KeyEvent>> {
    Ok(match poll_event(timeout)? {
        Some(Event::Key(key)) if key.kind == KeyEventKind::Press => {
            Some(key)
        }
        _ => None,
    })
}

#[must_use]
pub fn is_interrupt(key: KeyEvent) -> bool {
    key.code == KeyCode::Char('c')
        && key.modifiers.contains(KeyModifiers::CONTROL)
}

pub fn append_paste(value: &mut String, text: &str) {
    value.extend(text.chars().filter(|ch| !ch.is_control()));
}
