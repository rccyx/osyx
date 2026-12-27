use super::{
    Error, State,
    error::{OutsideSnafu, SearchSnafu},
};
use file_tree::Entry;
use nucleo::{
    Config, Injector, Nucleo,
    pattern::{CaseMatching, Normalization},
};
use ratatui::{crossterm::event::KeyCode, widgets::ListState};
use snafu::{OptionExt, ResultExt};
use std::{
    mem,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError},
    },
    thread,
};

pub(super) struct Search {
    pub query: String,
    pub editing: bool,
    pub scanning: bool,
    pub matches: u32,
    pub rows: Vec<Entry>,
    _matcher: Nucleo<Entry>,
    _cancel: Arc<AtomicBool>,
    _errors: Receiver<Error>,
    _return_cursor: ListState,
}

struct Scan {
    _root: PathBuf,
    _inject: Injector<Entry>,
    _stop: Arc<AtomicBool>,
    _errors: SyncSender<Error>,
}

const VISIBLE_MATCHES: u32 = 200;

impl Search {
    pub fn open(root: &Path, cursor: ListState) -> Self {
        let matcher = Nucleo::new(
            Config::DEFAULT.match_paths(),
            Arc::new(|| {}),
            Some(1),
            1,
        );
        let cancel = Arc::new(AtomicBool::new(false));
        let (errors, receiver) = mpsc::sync_channel(1);
        let scan = Scan {
            _root: root.to_path_buf(),
            _inject: matcher.injector(),
            _stop: Arc::clone(&cancel),
            _errors: errors,
        };
        thread::spawn(move || _scan(&scan));
        Self {
            query: String::new(),
            editing: true,
            scanning: true,
            matches: 0,
            rows: Vec::new(),
            _matcher: matcher,
            _cancel: cancel,
            _errors: receiver,
            _return_cursor: cursor,
        }
    }

    pub fn tick(&mut self, cursor: &mut ListState) -> Option<Error> {
        let status = self._matcher.tick(0);
        if status.changed {
            self._refresh(cursor);
        }
        match self._errors.try_recv() {
            Ok(error) => Some(error),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.scanning = status.running;
                None
            }
        }
    }

    // keeps the cursor on the same path when the matches reshuffle
    fn _refresh(&mut self, cursor: &mut ListState) {
        let selected = cursor
            .selected()
            .and_then(|index| self.rows.get(index))
            .map(|entry| entry.path.clone());
        let snapshot = self._matcher.snapshot();
        self.matches = snapshot.matched_item_count();
        self.rows.clear();
        self.rows.extend(
            snapshot
                .matched_items(..self.matches.min(VISIBLE_MATCHES))
                .map(|item| item.data.clone()),
        );
        let index = selected.and_then(|path| {
            self.rows.iter().position(|entry| entry.path == path)
        });
        let first = (!self.rows.is_empty()).then_some(0);
        cursor.select(index.or(first));
    }

    fn _edit(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char(ch) => self.query.push(ch),
            KeyCode::Backspace if !self.query.is_empty() => {
                self.query.pop();
            }
            _ => return,
        }
        self.rows.clear();
        self.matches = 0;
        self.scanning = true;
        self._matcher.pattern.reparse(
            0,
            &self.query,
            CaseMatching::Smart,
            Normalization::Smart,
            false,
        );
    }
}

impl Drop for Search {
    fn drop(&mut self) {
        self._cancel.store(true, Ordering::Relaxed);
    }
}

impl State {
    pub(super) fn search_key(&mut self, key: KeyCode) -> bool {
        if key == KeyCode::Char('/') && self._slash() {
            return true;
        }
        if key == KeyCode::Esc && self._search.is_some() {
            self.close_search();
            return true;
        }
        let Some(search) =
            self._search.as_mut().filter(|search| search.editing)
        else {
            return false;
        };
        match key {
            KeyCode::Enter | KeyCode::Tab => search.editing = false,
            KeyCode::Up | KeyCode::Down => tui::navigate(
                &mut self._cursor,
                tui::Movement {
                    count: search.rows.len(),
                    forward: key == KeyCode::Down,
                    wrap: false,
                },
            ),
            _ => search._edit(key),
        }
        true
    }

    pub(super) fn close_search(&mut self) {
        if let Some(mut search) = self._search.take() {
            self._cursor = mem::take(&mut search._return_cursor);
        }
    }

    pub(super) fn rows(&self) -> &[Entry] {
        self._search
            .as_ref()
            .map_or(&self._entries, |search| &search.rows)
    }

    // slash opens a search, or resumes editing one, and otherwise types
    fn _slash(&mut self) -> bool {
        let Some(search) = &mut self._search else {
            let cursor = mem::take(&mut self._cursor);
            self._search =
                Some(Search::open(&self._directory, cursor));
            return true;
        };
        if search.editing {
            return false;
        }
        search.editing = true;
        true
    }
}

// only the first error is kept, later ones would just repeat it on the
// status line
fn _scan(scan: &Scan) {
    for entry in file_tree::visible(&scan._root, None) {
        if scan._stop.load(Ordering::Relaxed) {
            return;
        }
        let indexed = entry
            .context(SearchSnafu)
            .and_then(|entry| _index(scan, entry));
        if let Err(error) = indexed {
            let _first = scan._errors.try_send(error);
        }
    }
}

fn _index(scan: &Scan, entry: Entry) -> Result<(), Error> {
    let label = entry
        .path
        .strip_prefix(&scan._root)
        .ok()
        .context(OutsideSnafu { path: &entry.path })?
        .to_string_lossy()
        .into_owned();
    scan._inject.push(entry, |_, columns| {
        if let Some(column) = columns.first_mut() {
            *column = label.into();
        }
    });
    Ok(())
}
