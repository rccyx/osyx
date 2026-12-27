use super::{
    Error,
    worker::{Message, Scan, Worker},
};
use crate::envfile::{self, Bindings, Selection};
use nucleo::{
    Config, Matcher, Utf32Str,
    pattern::{CaseMatching, Normalization, Pattern},
};
use ratatui::widgets::ListState;
use std::path::{Path, PathBuf};
use tui::Marks;

pub(super) struct State {
    pub query: String,
    pub filtering: bool,
    pub values_focused: bool,
    pub revealed: bool,
    pub files_cursor: ListState,
    pub keys_cursor: ListState,
    pub scan: Option<Scan>,
    pub rows: Vec<usize>,
    pub marked: Marks<PathBuf>,
    pub preview: Option<Result<Bindings, envfile::Error>>,
    pub notice: String,
    _requested: Vec<PathBuf>,
    _matcher: Matcher,
}

struct Ranking<'a> {
    query: &'a str,
    scan: &'a Scan,
    matcher: &'a mut Matcher,
}

pub(super) fn relative<'a>(path: &'a Path, root: &Path) -> &'a Path {
    path.strip_prefix(root).unwrap_or(path)
}

impl Default for State {
    fn default() -> Self {
        Self {
            query: String::new(),
            filtering: false,
            values_focused: false,
            revealed: false,
            files_cursor: ListState::default(),
            keys_cursor: ListState::default(),
            scan: None,
            rows: Vec::new(),
            marked: Marks::default(),
            preview: None,
            notice: String::new(),
            _requested: Vec::new(),
            _matcher: Matcher::new(Config::DEFAULT),
        }
    }
}

impl State {
    pub fn receive(&mut self, message: Message) {
        match message {
            Message::Scan(Ok(scan)) => {
                self.scan = Some(scan);
                self.filter();
            }
            Message::Scan(Err(error)) => {
                self.notice = tui::error_chain(&error);
            }
            Message::Preview { paths, bindings }
                if paths == self._requested =>
            {
                let has_values = bindings
                    .as_ref()
                    .is_ok_and(|values| !values.is_empty());
                self.keys_cursor.select(has_values.then_some(0));
                self.preview = Some(bindings);
            }
            Message::Preview { .. } => {}
        }
    }

    pub fn filter(&mut self) {
        let current = self._file().map(Path::to_owned);
        let Some(scan) = &self.scan else { return };
        self.rows = if self.query.is_empty() {
            (0..scan.files.len()).collect()
        } else {
            _rank(Ranking {
                query: &self.query,
                scan,
                matcher: &mut self._matcher,
            })
        };
        let selected = self
            .rows
            .iter()
            .position(|index| {
                scan.files.get(*index) == current.as_ref()
            })
            .or_else(|| (!self.rows.is_empty()).then_some(0));
        self.files_cursor.select(selected);
        self.revealed = false;
    }

    pub fn request(&mut self, worker: &Worker) -> Result<(), Error> {
        let selected = self
            .marked
            .picks(self._file().map(Path::to_path_buf).as_ref());
        if selected == self._requested {
            return Ok(());
        }
        self._requested.clone_from(&selected);
        self.preview = None;
        self.revealed = false;
        if !selected.is_empty() {
            worker.preview(selected)?;
        }
        Ok(())
    }

    pub fn toggle_mark(&mut self) {
        if let Some(path) = self._file().map(Path::to_owned) {
            self.marked.toggle(path);
        }
    }

    pub fn navigate(&mut self, next: bool) {
        self.revealed = false;
        let total = self._total();
        let cursor = if self.values_focused {
            &mut self.keys_cursor
        } else {
            &mut self.files_cursor
        };
        let Some(index) = cursor.selected() else {
            return;
        };
        let moved = if next {
            index.saturating_add(1).min(total.saturating_sub(1))
        } else {
            index.saturating_sub(1)
        };
        cursor.select(Some(moved));
    }

    pub const fn has_request(&self) -> bool {
        !self._requested.is_empty()
    }

    pub fn take_selection(
        &mut self,
    ) -> Result<Option<Selection>, Error> {
        Ok(self.preview.take().transpose()?.map(|bindings| {
            Selection {
                paths: std::mem::take(&mut self._requested),
                bindings,
            }
        }))
    }

    fn _total(&self) -> usize {
        if !self.values_focused {
            return self.rows.len();
        }
        self.preview
            .as_ref()
            .and_then(|result| result.as_ref().ok())
            .map_or(0, Bindings::len)
    }

    fn _file(&self) -> Option<&Path> {
        let index = self
            .files_cursor
            .selected()
            .and_then(|index| self.rows.get(index))?;
        self.scan.as_ref()?.files.get(*index).map(PathBuf::as_path)
    }
}

// best fuzzy score first, the scan order breaks ties
fn _rank(ranking: Ranking<'_>) -> Vec<usize> {
    let Ranking {
        query,
        scan,
        matcher,
    } = ranking;
    let pattern = Pattern::parse(
        query,
        CaseMatching::Smart,
        Normalization::Smart,
    );
    let mut buffer = Vec::new();
    let mut scores: Vec<_> = scan
        .files
        .iter()
        .enumerate()
        .filter_map(|(index, path)| {
            let label = relative(path, &scan.root).to_string_lossy();
            let score = pattern
                .score(Utf32Str::new(&label, &mut buffer), matcher)?;
            Some((index, score))
        })
        .collect();
    scores.sort_by(|left, right| {
        right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0))
    });
    scores.into_iter().map(|(index, _)| index).collect()
}
