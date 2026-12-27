use crate::{
    Error,
    terminal::{Input, Output, Terminal},
    theme::{self, Theme},
};
use ratatui::{
    Frame,
    style::{Color, Modifier, Style},
};

pub struct Session {
    _terminal: Terminal,
}

impl Session {
    pub fn open(input: Input) -> Result<Self, Error> {
        Self::_open(input, Output::Stdio)
    }

    pub fn open_tty(input: Input) -> Result<Self, Error> {
        Self::_open(input, Output::Tty)
    }

    pub fn draw(
        &mut self,
        render: impl FnOnce(&mut Frame<'_>, Theme),
    ) -> Result<(), Error> {
        let theme = theme::current()?;
        self._terminal.draw(|frame| {
            _paint_foreground(frame, theme);
            render(frame, theme);
            _mute_dim(frame, theme);
        })
    }

    pub fn suspend<T, E: From<Error>>(
        &mut self,
        operation: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, E> {
        self._terminal.suspend(operation)
    }

    // no terminal is the more basic failure, so it's reported before a
    // missing theme. a bad theme drops the terminal, which restores it
    fn _open(input: Input, output: Output) -> Result<Self, Error> {
        let terminal = Terminal::open(input, output)?;
        theme::current()?;
        Ok(Self {
            _terminal: terminal,
        })
    }
}

fn _paint_foreground(frame: &mut Frame<'_>, theme: Theme) {
    if theme.foreground == Color::Reset {
        return;
    }
    let area = frame.area();
    frame
        .buffer_mut()
        .set_style(area, Style::new().fg(theme.foreground));
}

// terminals render DIM inconsistently, so it becomes the muted color
fn _mute_dim(frame: &mut Frame<'_>, theme: Theme) {
    for cell in &mut frame.buffer_mut().content {
        if cell.modifier.contains(Modifier::DIM) {
            cell.modifier.remove(Modifier::DIM);
            cell.set_fg(theme.muted);
        }
    }
}
