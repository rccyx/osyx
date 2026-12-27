use super::{
    Error,
    geometry::Geometry,
    images::Key,
    job::{Job, Report},
};
use crate::library;
use ratatui::{
    crossterm::event::{
        Event, KeyCode, KeyEvent, KeyEventKind, MouseButton,
        MouseEvent, MouseEventKind,
    },
    layout::Position,
};
use std::path::PathBuf;

pub(super) enum Action {
    Continue,
    Exit,
    Work(Job),
}

pub(super) struct State {
    pub root: PathBuf,
    _files: Vec<PathBuf>,
    _visible: Vec<usize>,
    pub selected: usize,
    pub top: usize,
    pub query: String,
    pub search: bool,
    pub status: String,
    pub error: bool,
}

#[derive(Clone, Copy)]
struct ThumbnailRange {
    start: usize,
    count: usize,
}

#[derive(Clone, Copy)]
pub(super) struct GalleryInput<'a, E> {
    pub event: E,
    pub layout: &'a Geometry,
}

impl State {
    pub(super) const fn new(root: PathBuf) -> Self {
        Self {
            root,
            _files: Vec::new(),
            _visible: Vec::new(),
            selected: 0,
            top: 0,
            query: String::new(),
            search: false,
            status: String::new(),
            error: false,
        }
    }

    pub(super) fn receive(
        &mut self,
        report: Result<Report, Error>,
    ) -> bool {
        self.error = report.is_err();
        match report {
            Ok(Report::Scanned(files)) => {
                let previous = self.path(self.selected).cloned();
                self._files = files;
                self._filter(previous.as_ref());
                self.status = format!("{} images", self._files.len());
                true
            }
            Ok(Report::Applied(path)) => {
                self.status =
                    format!("Applied {}", library::name(&path));
                false
            }
            Err(error) => {
                self.status = tui::error_chain(&error);
                false
            }
        }
    }

    pub(super) fn event(
        &mut self,
        gallery_input: GalleryInput<'_, Event>,
    ) -> Action {
        let GalleryInput { event, layout } = gallery_input;
        match event {
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                self._key(GalleryInput { event: key, layout })
            }
            Event::Mouse(mouse) if !self.search => {
                self._mouse(GalleryInput {
                    event: mouse,
                    layout,
                });
                Action::Continue
            }
            Event::Paste(text) if self.search => {
                tui::append_paste(&mut self.query, &text);
                self._filter(None);
                Action::Continue
            }
            _ => Action::Continue,
        }
    }

    pub(super) fn position(&mut self, layout: &Geometry) {
        let columns = layout.columns();
        let rows = layout
            .capacity()
            .checked_div(columns)
            .unwrap_or_default()
            .max(1);
        let current =
            self.selected.checked_div(columns).unwrap_or_default();
        let first = self.top.checked_div(columns).unwrap_or_default();
        self.top = first
            .min(current)
            .max(current.saturating_sub(rows.saturating_sub(1)))
            .saturating_mul(columns);
    }

    pub(super) fn path(&self, row: usize) -> Option<&PathBuf> {
        self._visible
            .get(row)
            .and_then(|index| self._files.get(*index))
    }

    pub(super) fn image_keys(&self, layout: &Geometry) -> Vec<Key> {
        let mut keys = self._tile_keys(ThumbnailRange {
            start: self.top,
            count: layout.capacity(),
        });
        if let Some(path) = self.path(self.selected) {
            keys.push(Key::Preview(path.clone()));
        }
        keys
    }

    pub(super) fn next_row(&self, layout: &Geometry) -> Vec<Key> {
        self._tile_keys(ThumbnailRange {
            start: self.top.saturating_add(layout.capacity()),
            count: layout.columns(),
        })
    }

    fn _tile_keys(
        &self,
        thumbnail_range: ThumbnailRange,
    ) -> Vec<Key> {
        let ThumbnailRange { start, count } = thumbnail_range;
        (0..count)
            .filter_map(|index| {
                self.path(start.saturating_add(index))
            })
            .cloned()
            .map(Key::Tile)
            .collect()
    }

    fn _key(
        &mut self,
        gallery_input: GalleryInput<'_, KeyEvent>,
    ) -> Action {
        let GalleryInput { event: key, layout } = gallery_input;
        if tui::is_interrupt(key) {
            return Action::Exit;
        }
        if self.search {
            self._search_key(key.code);
            return Action::Continue;
        }
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => Action::Exit,
            KeyCode::Char('/') => {
                self.search = true;
                Action::Continue
            }
            KeyCode::Char('r') => {
                Action::Work(Job::Scan(self.root.clone()))
            }
            KeyCode::Enter => self
                .path(self.selected)
                .map_or(Action::Continue, |path| {
                    Action::Work(Job::Apply(path.clone()))
                }),
            code => {
                self._navigate(GalleryInput {
                    event: code,
                    layout,
                });
                Action::Continue
            }
        }
    }

    fn _search_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Esc | KeyCode::Enter => self.search = false,
            KeyCode::Backspace => {
                self.query.pop();
            }
            KeyCode::Char(ch) if !ch.is_control() => {
                self.query.push(ch);
            }
            _ => return,
        }
        if self.search {
            self._filter(None);
        }
    }

    fn _navigate(
        &mut self,
        gallery_input: GalleryInput<'_, KeyCode>,
    ) {
        let GalleryInput { event: key, layout } = gallery_input;
        let next = match key {
            KeyCode::Left | KeyCode::Char('h') => {
                self.selected.saturating_sub(1)
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.selected.saturating_add(1)
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.selected.saturating_sub(layout.columns())
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.selected.saturating_add(layout.columns())
            }
            KeyCode::PageUp => {
                self.selected.saturating_sub(layout.capacity())
            }
            KeyCode::PageDown => {
                self.selected.saturating_add(layout.capacity())
            }
            _ => return,
        };
        self.selected =
            next.min(self._visible.len().saturating_sub(1));
    }

    fn _mouse(
        &mut self,
        gallery_input: GalleryInput<'_, MouseEvent>,
    ) {
        let GalleryInput {
            event: mouse,
            layout,
        } = gallery_input;
        match mouse.kind {
            MouseEventKind::Moved
            | MouseEventKind::Down(MouseButton::Left) => {
                self._hover(GalleryInput {
                    event: Position::new(mouse.column, mouse.row),
                    layout,
                });
            }
            MouseEventKind::ScrollUp => {
                self._navigate(GalleryInput {
                    event: KeyCode::Up,
                    layout,
                });
            }
            MouseEventKind::ScrollDown => {
                self._navigate(GalleryInput {
                    event: KeyCode::Down,
                    layout,
                });
            }
            _ => {}
        }
    }

    fn _hover(&mut self, gallery_input: GalleryInput<'_, Position>) {
        let GalleryInput {
            event: position,
            layout,
        } = gallery_input;
        let Some(index) = layout.hit(position) else {
            return;
        };
        let row = self.top.saturating_add(index);
        if self.path(row).is_some() {
            self.selected = row;
        }
    }

    fn _filter(&mut self, previous: Option<&PathBuf>) {
        let query = self.query.to_lowercase();
        self._visible = self
            ._files
            .iter()
            .enumerate()
            .filter(|(_, path)| {
                library::name(path).to_lowercase().contains(&query)
            })
            .map(|(index, _)| index)
            .collect();
        self.selected = previous
            .and_then(|path| self._position(path))
            .unwrap_or_default();
        self.top = 0;
    }

    fn _position(&self, path: &PathBuf) -> Option<usize> {
        self._visible
            .iter()
            .position(|index| self._files.get(*index) == Some(path))
    }
}
