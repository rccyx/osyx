use super::{Error, State, error::NoPaneSnafu, pane::Pane, popup};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use snafu::OptionExt;

impl State {
    pub fn key(&mut self, key: KeyEvent) -> Result<bool, Error> {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => return Ok(true),
            KeyCode::Tab | KeyCode::BackTab => {
                self.active = 1_usize.saturating_sub(self.active);
            }
            KeyCode::Char(' ') => self.mark()?,
            KeyCode::Char('x') => self.marked.clear(),
            KeyCode::F(5) | KeyCode::Char('c' | 'a') => {
                popup::transfer(self, false)?;
            }
            KeyCode::F(6) | KeyCode::Char('m') => {
                popup::transfer(self, true)?;
            }
            KeyCode::Char('d') | KeyCode::Delete => {
                popup::delete(self)?;
            }
            KeyCode::Char('n') => popup::name(self)?,
            KeyCode::Char('r') if control => self.refresh()?,
            KeyCode::Char('r') => popup::rename(self)?,
            code => self._move(code)?,
        }
        Ok(false)
    }

    fn _move(&mut self, code: KeyCode) -> Result<(), Error> {
        let pane = self._pane_mut()?;
        match code {
            KeyCode::Up | KeyCode::Char('k') => pane.navigate(false),
            KeyCode::Down | KeyCode::Char('j') => pane.navigate(true),
            KeyCode::Enter | KeyCode::Right => pane.enter()?,
            KeyCode::Backspace | KeyCode::Left => pane.parent()?,
            _ => (),
        }
        Ok(())
    }

    fn _pane_mut(&mut self) -> Result<&mut Pane, Error> {
        self.panes
            .get_mut(self.active)
            .context(NoPaneSnafu { index: self.active })
    }
}
