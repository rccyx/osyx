use super::{
    Error,
    wheel::{Selection, Turn, Wheel},
};
use crate::{
    clock,
    delay::Delay,
    queue::{Change, Draft, Mutation, Queue, Reminder},
};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use std::time::{Duration, Instant};

#[derive(PartialEq, Eq)]
pub enum Focus {
    Message,
    Wheels,
}

pub enum Intent {
    Add,
    Edit(Reminder),
    Snooze(Reminder),
}

pub struct Form {
    pub message: String,
    pub delay: Delay,
    pub wheel: Wheel,
    pub focus: Focus,
    pub intent: Intent,
    _initial: Delay,
    _digits: Option<Digits>,
}

#[derive(Clone, Copy)]
pub struct Stroke {
    pub event: KeyEvent,
    pub at: Instant,
}

struct Digits {
    number: i32,
    at: Instant,
}

const DEFAULT_TIME: Delay = Delay::from_seconds(60);
const DIGIT_TIMEOUT: Duration = Duration::from_millis(500);

#[cfg(test)]
#[path = "../../tests/unit/form.rs"]
mod tests;

impl Form {
    pub fn new(intent: Intent, now: i64) -> Self {
        let message = match &intent {
            Intent::Add => String::new(),
            Intent::Edit(reminder) | Intent::Snooze(reminder) => {
                reminder.message.clone()
            }
        };
        let delay = match &intent {
            Intent::Edit(reminder) => _remaining(reminder, now),
            Intent::Add | Intent::Snooze(_) => DEFAULT_TIME,
        };
        Self {
            message,
            delay,
            wheel: Wheel::Minutes,
            focus: Focus::Wheels,
            intent,
            _initial: delay,
            _digits: None,
        }
    }

    pub fn due(&self, now: i64) -> i64 {
        if let Intent::Edit(reminder) = &self.intent
            && self.delay == self._initial
        {
            return reminder.due;
        }
        clock::deadline(now, self.delay)
    }

    pub fn save(&self, queue: &Queue) -> Result<String, Error> {
        let due = self.due(clock::now()?);
        let when = clock::stamp(due)?;
        let draft = || Draft {
            message: self.message.clone(),
            due,
        };
        match &self.intent {
            Intent::Add => {
                queue.add(&draft())?;
            }
            Intent::Edit(reminder) => {
                queue.change(Mutation {
                    reminder,
                    change: Change::Edit(draft()),
                })?;
            }
            Intent::Snooze(reminder) => {
                queue.change(Mutation {
                    reminder,
                    change: Change::Snooze(due),
                })?;
            }
        }
        Ok(format!("Saved for {when}"))
    }

    pub fn advance(&mut self) -> bool {
        self._commit_digits();
        match self.focus {
            Focus::Message => true,
            Focus::Wheels if self.is_snooze() => true,
            Focus::Wheels => {
                self.focus = Focus::Message;
                false
            }
        }
    }

    pub fn back(&mut self) -> bool {
        if self.focus == Focus::Wheels {
            return false;
        }
        self.focus = Focus::Wheels;
        true
    }

    pub const fn is_snooze(&self) -> bool {
        matches!(self.intent, Intent::Snooze(_))
    }

    pub fn paste(&mut self, text: &str) {
        if self.focus == Focus::Message {
            tui::append_paste(&mut self.message, text);
        }
    }

    pub fn tick(&mut self, at: Instant) {
        if self._digits.as_ref().is_some_and(|digits| {
            at.duration_since(digits.at) >= DIGIT_TIMEOUT
        }) {
            self._commit_digits();
        }
    }

    pub fn key(&mut self, stroke: Stroke) {
        let Stroke { event, at } = stroke;
        self.tick(at);

        if self.focus == Focus::Message {
            _text(&mut self.message, event.code);
            return;
        }

        match event.code {
            KeyCode::Char('0'..='9')
                if event.kind == KeyEventKind::Press =>
            {
                self._type(stroke);
            }
            KeyCode::Left => self._select(self.wheel.left()),
            KeyCode::Right => self._select(self.wheel.right()),
            KeyCode::Up => self._spin(-1),
            KeyCode::Down => self._spin(1),
            KeyCode::Backspace => self._digits = None,
            _ => {}
        }
    }

    // typed digits roll, so only the last two count toward the wheel
    fn _type(&mut self, stroke: Stroke) {
        let Stroke { event, at } = stroke;
        let KeyCode::Char(ch) = event.code else {
            return;
        };
        let digit = ch.to_digit(10).unwrap_or_default().cast_signed();
        let previous = self
            ._digits
            .as_ref()
            .map_or(0, |digits| digits.number % 10);
        self._digits = Some(Digits {
            number: previous.saturating_mul(10).saturating_add(digit),
            at,
        });
    }

    fn _select(&mut self, wheel: Wheel) {
        self._commit_digits();
        self.wheel = wheel;
    }

    fn _spin(&mut self, offset: i32) {
        self._commit_digits();
        self.delay = self.wheel.spin(Turn {
            delay: self.delay,
            offset,
        });
    }

    fn _commit_digits(&mut self) {
        if let Some(digits) = self._digits.take() {
            self.delay = self.wheel.select(Selection {
                delay: self.delay,
                number: digits.number,
            });
        }
    }
}

// an edit starts from the time left, rounded up to whole seconds
fn _remaining(reminder: &Reminder, now: i64) -> Delay {
    let seconds = reminder
        .due
        .saturating_sub(now)
        .max(0)
        .unsigned_abs()
        .div_ceil(1_000);
    Delay::from_seconds(u32::try_from(seconds).unwrap_or(u32::MAX))
}

fn _text(value: &mut String, key: KeyCode) {
    match key {
        KeyCode::Backspace => {
            value.pop();
        }
        KeyCode::Char(ch) if !ch.is_control() => value.push(ch),
        _ => {}
    }
}
