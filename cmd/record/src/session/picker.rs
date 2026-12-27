use super::error::{
    ClearSnafu, CursorSnafu, DrawSnafu, Error, InputSnafu,
    NoDevicesSnafu, NoTerminalSnafu, RawModeSnafu, RestoreSnafu,
    TerminalSnafu,
};
use audio::capture::Device;
use ratatui::{
    Terminal, TerminalOptions, Viewport,
    backend::CrosstermBackend,
    crossterm::{
        event::{
            self, Event, KeyCode, KeyEvent, KeyEventKind,
            KeyModifiers,
        },
        terminal::{disable_raw_mode, enable_raw_mode},
    },
    style::{Modifier, Style},
    widgets::{Block, List, ListState},
};
use snafu::{ResultExt, ensure};
use std::io::{self, IsTerminal, Stdout};

type Term = Terminal<CrosstermBackend<Stdout>>;

#[derive(Debug, PartialEq, Eq)]
enum Choice {
    Continue,
    Cancel,
    Select(String),
}

struct Picker<'a> {
    _title: &'a str,
    _devices: &'a [Device],
    _query: String,
    _state: ListState,
}

// none means the user cancelled
pub(super) fn choose(
    title: &str,
    devices: &[Device],
) -> Result<Option<String>, Error> {
    ensure!(!devices.is_empty(), NoDevicesSnafu { title });
    ensure!(
        io::stdin().is_terminal() && io::stdout().is_terminal(),
        NoTerminalSnafu { title }
    );
    enable_raw_mode().context(RawModeSnafu)?;
    let choice = _prompt(Picker::new(title, devices));
    // raw mode goes away even when the picker failed
    let raw = disable_raw_mode();
    let choice = choice?;
    raw.context(RestoreSnafu)?;
    Ok(choice)
}

fn _prompt(mut picker: Picker<'_>) -> Result<Option<String>, Error> {
    let options = TerminalOptions {
        viewport: Viewport::Inline(8),
    };
    let mut terminal = Terminal::with_options(
        CrosstermBackend::new(io::stdout()),
        options,
    )
    .context(TerminalSnafu)?;
    let choice = picker._run(&mut terminal);
    let clear = terminal.clear();
    let cursor = terminal.show_cursor();
    let choice = choice?;
    clear.context(ClearSnafu)?;
    cursor.context(CursorSnafu)?;
    Ok(choice)
}

// releases and non key events don't change the picker
fn _read() -> Result<Option<KeyEvent>, Error> {
    let Event::Key(key) = event::read().context(InputSnafu)? else {
        return Ok(None);
    };
    Ok((key.kind != KeyEventKind::Release).then_some(key))
}

fn _row(device: &Device) -> String {
    let muted = if device.muted { " [muted]" } else { "" };
    format!("{}{}  ({})", device.label, muted, device.name)
}

impl<'a> Picker<'a> {
    fn new(title: &'a str, devices: &'a [Device]) -> Self {
        Self {
            _title: title,
            _devices: devices,
            _query: String::new(),
            _state: ListState::default().with_selected(Some(0)),
        }
    }

    fn _visible(&self) -> Vec<&'a Device> {
        let query = self._query.to_lowercase();
        self._devices
            .iter()
            .filter(|device| {
                device.label.to_lowercase().contains(&query)
                    || device.name.to_lowercase().contains(&query)
            })
            .collect()
    }

    fn _run(
        &mut self,
        terminal: &mut Term,
    ) -> Result<Option<String>, Error> {
        loop {
            self._draw(terminal)?;
            let choice = _read()?
                .map_or(Choice::Continue, |key| self._input(key));
            match choice {
                Choice::Continue => (),
                Choice::Cancel => return Ok(None),
                Choice::Select(name) => return Ok(Some(name)),
            }
        }
    }

    fn _draw(&mut self, terminal: &mut Term) -> Result<(), Error> {
        let rows = self._visible();
        let block = Block::bordered()
            .title(format!(
                " {} > {} ({}/{}) ",
                self._title,
                self._query,
                rows.len(),
                self._devices.len()
            ))
            .title_bottom(" ↑↓ move | enter select | esc cancel ");
        let list = List::new(rows.iter().map(|device| _row(device)))
            .block(block)
            .highlight_symbol("› ")
            .highlight_style(
                Style::default().add_modifier(Modifier::REVERSED),
            );
        terminal
            .draw(|frame| {
                frame.render_stateful_widget(
                    list,
                    frame.area(),
                    &mut self._state,
                );
            })
            .context(DrawSnafu)?;
        Ok(())
    }

    fn _input(&mut self, key: KeyEvent) -> Choice {
        let selected = self._state.selected();
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        let typing = !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
        match key.code {
            KeyCode::Esc => Choice::Cancel,
            KeyCode::Char('c') if control => Choice::Cancel,
            KeyCode::Enter => self._pick(selected),
            KeyCode::Up => self
                ._move(selected.map(|index| index.saturating_sub(1))),
            KeyCode::Down => self
                ._move(selected.map(|index| index.saturating_add(1))),
            KeyCode::Backspace => self._erase(),
            KeyCode::Char(character) if typing => {
                self._type(character)
            }
            _ => Choice::Continue,
        }
    }

    fn _pick(&self, selected: Option<usize>) -> Choice {
        let visible = self._visible();
        let Some(device) =
            selected.and_then(|index| visible.get(index))
        else {
            return Choice::Continue;
        };
        Choice::Select(device.name.clone())
    }

    fn _erase(&mut self) -> Choice {
        // backspace on an empty query has nothing to remove
        let _erased = self._query.pop();
        self._move(Some(0))
    }

    fn _type(&mut self, character: char) -> Choice {
        self._query.push(character);
        self._move(Some(0))
    }

    // the selection clamps to the last match, and clears without one
    fn _move(&mut self, index: Option<usize>) -> Choice {
        let last = self._visible().len().checked_sub(1);
        self._state.select(
            index.and_then(|index| last.map(|last| index.min(last))),
        );
        Choice::Continue
    }
}

#[cfg(test)]
#[path = "../../tests/unit/picker.rs"]
mod tests;
