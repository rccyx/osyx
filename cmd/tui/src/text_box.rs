use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::ops::Range;

// one line of text, with a cursor that can go anywhere in it
#[derive(Clone, Debug, Default)]
pub struct TextBox {
    text: String,
    cursor: usize,
}

impl TextBox {
    #[must_use]
    pub const fn new(text: String) -> Self {
        let cursor = text.len();
        Self { text, cursor }
    }

    #[must_use]
    pub const fn value(&self) -> &str {
        self.text.as_str()
    }

    #[must_use]
    pub fn shown(&self) -> String {
        format!("{}▏{}", self._before(), self._after())
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
    }

    pub fn paste(&mut self, text: &str) {
        for ch in text.chars().filter(|ch| !ch.is_control()) {
            self._insert(ch);
        }
    }

    // true when the text changed, a moved cursor doesn't count
    pub fn key(&mut self, key: KeyEvent) -> bool {
        let length = self.text.len();
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        let plain = !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
        match key.code {
            KeyCode::Left if control => {
                self.cursor = self._word_left();
            }
            KeyCode::Right if control => {
                self.cursor = self._word_right();
            }
            KeyCode::Left => self.cursor = self._left(),
            KeyCode::Right => self.cursor = self._right(),
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.text.len(),
            KeyCode::Backspace => {
                let range = self._left()..self.cursor;
                self._remove(range);
            }
            KeyCode::Delete => {
                let range = self.cursor..self._right();
                self._remove(range);
            }
            KeyCode::Char('u') if control => self.clear(),
            KeyCode::Char(ch) if plain && !ch.is_control() => {
                self._insert(ch);
            }
            _ => (),
        }
        self.text.len() != length
    }

    fn _insert(&mut self, ch: char) {
        self.text.insert(self.cursor, ch);
        self.cursor = self.cursor.saturating_add(ch.len_utf8());
    }

    fn _remove(&mut self, range: Range<usize>) {
        self.cursor = range.start;
        self.text.replace_range(range, "");
    }

    fn _before(&self) -> &str {
        self.text.get(..self.cursor).unwrap_or_default()
    }

    fn _after(&self) -> &str {
        self.text.get(self.cursor..).unwrap_or_default()
    }

    fn _left(&self) -> usize {
        self._before()
            .char_indices()
            .next_back()
            .map_or(0, |(index, _)| index)
    }

    fn _right(&self) -> usize {
        self._after().chars().next().map_or(self.cursor, |ch| {
            self.cursor.saturating_add(ch.len_utf8())
        })
    }

    fn _word_left(&self) -> usize {
        self._before()
            .trim_end_matches(_separator)
            .char_indices()
            .rev()
            .find(|(_, ch)| _separator(*ch))
            .map_or(0, |(index, ch)| {
                index.saturating_add(ch.len_utf8())
            })
    }

    fn _word_right(&self) -> usize {
        let after = self._after();
        let rest = after.trim_start_matches(_separator);
        let word = rest.find(_separator).unwrap_or(rest.len());
        self.text
            .len()
            .saturating_sub(rest.len())
            .saturating_add(word)
    }
}

fn _separator(ch: char) -> bool {
    !ch.is_alphanumeric()
}

#[cfg(test)]
#[path = "../tests/unit/text_box.rs"]
mod tests;
