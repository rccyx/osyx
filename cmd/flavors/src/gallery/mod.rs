mod error;
mod grid;
mod view;

use crate::palette::Catalog;
use error::PollSnafu;
use grid::Grid;
use nucleo::{
    Config, Matcher,
    pattern::{AtomKind, CaseMatching, Normalization, Pattern},
};
use ratatui::{
    crossterm::event::{
        Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers,
        MouseButton, MouseEvent, MouseEventKind,
    },
    layout::{Position, Rect},
};
use snafu::ResultExt;
use std::time::Duration;
use tui::{Input, Scene, Session};

pub use error::Error;

struct Gallery<'a> {
    _catalog: &'a Catalog,
    _grid: Grid,
    _selected: usize,
    _query: String,
    _matches: Vec<usize>,
}

enum Step {
    Stay,
    Redraw,
    Close,
    Apply,
}

pub fn pick(catalog: &Catalog) -> Result<Option<&str>, Error> {
    let mut session = Session::open_tty(Input::Mouse)?;
    let matches = (0..catalog.palettes.len()).collect();
    let mut gallery = Gallery {
        _catalog: catalog,
        _grid: Grid::new(Rect::default(), 0),
        _selected: catalog.active.unwrap_or(0),
        _query: String::new(),
        _matches: matches,
    };
    let mut dirty = true;

    loop {
        if dirty {
            gallery._render(&mut session)?;
            dirty = false;
        }

        let Some(event) = tui::poll_event(Duration::from_millis(100))
            .context(PollSnafu)?
        else {
            continue;
        };

        let selected = gallery._selected;
        match gallery._event(&event) {
            Step::Close => return Ok(None),
            Step::Apply => return Ok(gallery._name()),
            Step::Redraw => dirty = true,
            Step::Stay => (),
        }
        dirty |= selected != gallery._selected;
    }
}

impl<'a> Gallery<'a> {
    fn _render(
        &mut self,
        session: &mut Session,
    ) -> Result<(), Error> {
        session.draw(|frame, theme| {
            self.draw(Scene {
                state: frame,
                theme,
            });
        })?;
        Ok(())
    }

    fn _event(&mut self, event: &Event) -> Step {
        match event {
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                self._key(*key)
            }
            Event::Mouse(mouse) => self._mouse(*mouse),
            Event::Resize(..) => Step::Redraw,
            _ => Step::Stay,
        }
    }

    fn _key(&mut self, key: KeyEvent) -> Step {
        if tui::is_interrupt(key) {
            return Step::Close;
        }

        let (selected, columns) =
            (self._selected, self._grid.columns());
        let index = match key.code {
            KeyCode::Esc => return Step::Close,
            KeyCode::Enter
                if !self._matches.is_empty()
                    && !self._grid.is_empty() =>
            {
                return Step::Apply;
            }
            KeyCode::Backspace if !self._query.is_empty() => {
                self._query.pop();
                self._filter();
                return Step::Redraw;
            }
            KeyCode::Char('u')
                if key.modifiers.contains(KeyModifiers::CONTROL)
                    && !self._query.is_empty() =>
            {
                self._query.clear();
                self._filter();
                return Step::Redraw;
            }
            KeyCode::Char(character)
                if !key.modifiers.contains(KeyModifiers::CONTROL)
                    && !key.modifiers.contains(KeyModifiers::ALT) =>
            {
                self._query.push(character);
                self._filter();
                return Step::Redraw;
            }
            KeyCode::Left => selected.saturating_sub(1),
            KeyCode::Right => selected.saturating_add(1),
            KeyCode::Up => selected.saturating_sub(columns),
            KeyCode::Down => selected.saturating_add(columns),
            KeyCode::Home => 0,
            KeyCode::End => usize::MAX,
            _ => return Step::Stay,
        };

        self._select(index);
        Step::Stay
    }

    fn _mouse(&mut self, mouse: MouseEvent) -> Step {
        let (selected, columns) =
            (self._selected, self._grid.columns());
        let index = match mouse.kind {
            MouseEventKind::Moved
            | MouseEventKind::Down(MouseButton::Left) => {
                return self._point(mouse);
            }
            MouseEventKind::ScrollUp => {
                selected.saturating_sub(columns)
            }
            MouseEventKind::ScrollDown => {
                selected.saturating_add(columns)
            }
            _ => return Step::Stay,
        };

        self._select(index);
        Step::Stay
    }

    // Hovering selects a card and clicking applies it.
    fn _point(&mut self, mouse: MouseEvent) -> Step {
        let Some(index) =
            self._hit(Position::new(mouse.column, mouse.row))
        else {
            return Step::Stay;
        };

        self._select(index);
        if mouse.kind == MouseEventKind::Down(MouseButton::Left) {
            Step::Apply
        } else {
            Step::Stay
        }
    }

    fn _select(&mut self, index: usize) {
        self._selected =
            index.min(self._matches.len().saturating_sub(1));
    }

    fn _filter(&mut self) {
        self._matches = _search(self._catalog, &self._query);
        self._selected = if self._query.is_empty() {
            self._catalog.active.unwrap_or(0)
        } else {
            0
        };
    }

    fn _name(&self) -> Option<&'a str> {
        let index = *self._matches.get(self._selected)?;
        self._catalog
            .palettes
            .get(index)
            .map(|palette| palette.name.as_str())
    }

    fn _hit(&self, point: Position) -> Option<usize> {
        self._grid
            .slots()
            .take_while(|(index, _)| *index < self._matches.len())
            .find_map(|(index, area)| {
                area.contains(point).then_some(index)
            })
    }
}

fn _search(catalog: &Catalog, query: &str) -> Vec<usize> {
    let pattern = Pattern::new(
        query,
        CaseMatching::Ignore,
        Normalization::Smart,
        AtomKind::Fuzzy,
    );
    let palettes = &catalog.palettes;
    let names = palettes.iter().map(|palette| palette.name.as_str());
    pattern
        .match_list(names, &mut Matcher::new(Config::DEFAULT))
        .into_iter()
        .filter_map(|(name, _)| {
            palettes.iter().position(|palette| palette.name == name)
        })
        .collect()
}
