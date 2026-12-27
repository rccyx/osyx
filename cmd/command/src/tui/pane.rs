use super::{
    error::{DirectorySnafu, Error, OpenSnafu, ReadSnafu},
    scan::{Scan, Search},
};
use nucleo::{
    Config, Nucleo,
    pattern::{CaseMatching, Normalization},
};
use ratatui::widgets::ListState;
use snafu::{ResultExt, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};
use tui::Movement;

#[derive(Clone, Debug)]
pub(super) struct Node {
    pub path: PathBuf,
    pub directory: bool,
    pub symlink: bool,
}

pub(super) struct Pane {
    pub root: PathBuf,
    pub rows: Vec<Node>,
    pub selection: ListState,
    pub query: String,
    pub searching: bool,
    pub editing: bool,
    _directories: bool,
    _matcher: Nucleo<Node>,
    _scan: Option<Scan>,
}

// milliseconds the matcher may block per frame
const MATCH_WAIT: u64 = 5;

impl Pane {
    pub fn open(
        root: &Path,
        directories: bool,
    ) -> Result<Self, Error> {
        let mut pane = Self {
            root: _directory(root)?,
            rows: Vec::new(),
            selection: ListState::default(),
            query: String::new(),
            searching: false,
            editing: false,
            _directories: directories,
            _matcher: Nucleo::new(
                Config::DEFAULT.match_paths(),
                Arc::new(|| {}),
                Some(2),
                1,
            ),
            _scan: None,
        };
        pane.reload()?;
        Ok(pane)
    }

    pub fn navigate(&mut self, forward: bool) {
        tui::navigate(
            &mut self.selection,
            Movement {
                count: self.rows.len(),
                forward,
                wrap: true,
            },
        );
    }

    pub fn selected(&self) -> Option<&Node> {
        self.rows.get(self.selection.selected()?)
    }

    pub fn reload(&mut self) -> Result<(), Error> {
        self._scan = None;
        self.searching = false;
        self.editing = false;
        self.query.clear();
        self._matcher.restart(true);
        let root = &self.root;
        ensure!(root.is_dir(), DirectorySnafu { path: root });
        let entries = file_tree::list(root)
            .context(OpenSnafu { path: root })?;
        let mut rows: Vec<_> = entries
            .into_iter()
            .map(Node::from_entry)
            .filter(|node| !self._directories || node.directory)
            .collect();
        rows.sort_by(|left, right| {
            right
                .directory
                .cmp(&left.directory)
                .then_with(|| left.path.cmp(&right.path))
        });
        self.rows = rows;
        self.selection.select((!self.rows.is_empty()).then_some(0));
        Ok(())
    }

    pub fn enter(&mut self) -> Result<(), Error> {
        let path = self
            .selected()
            .filter(|node| node.directory)
            .map(|node| node.path.clone());
        if let Some(path) = path {
            self.root = _directory(&path)?;
            self.reload()?;
        }
        Ok(())
    }

    pub fn parent(&mut self) -> Result<(), Error> {
        if let Some(parent) = self.root.parent() {
            self.root = parent.to_path_buf();
            self.reload()?;
        }
        Ok(())
    }

    pub fn search(&mut self) {
        self._scan = None;
        self._matcher.restart(true);
        self.searching = true;
        self.editing = true;
        self.query.clear();
        self.rows.clear();
        self.selection.select(None);
        self._scan = Some(Scan::start(Search {
            root: self.root.clone(),
            directories: self._directories,
            injector: self._matcher.injector(),
        }));
        self.reparse();
    }

    pub fn reparse(&mut self) {
        self._matcher.pattern.reparse(
            0,
            &self.query,
            CaseMatching::Smart,
            Normalization::Smart,
            false,
        );
    }

    pub fn tick(&mut self) -> Option<Error> {
        if !self.searching {
            return None;
        }
        if self._matcher.tick(MATCH_WAIT).changed {
            self._rematch();
        }
        self._scan
            .as_ref()
            .and_then(|scan| scan.errors.try_iter().last())
    }

    // the selection follows its path across rematches, or falls back
    // to the top row
    fn _rematch(&mut self) {
        let selected = self.selected().map(|node| node.path.clone());
        self.rows = self
            ._matcher
            .snapshot()
            .matched_items(..)
            .map(|item| item.data.clone())
            .collect();
        let index = selected
            .and_then(|path| {
                self.rows.iter().position(|node| node.path == path)
            })
            .or_else(|| (!self.rows.is_empty()).then_some(0));
        self.selection.select(index);
    }
}

impl Node {
    pub fn from_entry(entry: file_tree::Entry) -> Self {
        Self {
            directory: entry.kind.is_dir()
                || (entry.kind.is_symlink() && entry.path.is_dir()),
            symlink: entry.kind.is_symlink(),
            path: entry.path,
        }
    }

    pub fn read(path: PathBuf) -> Result<Self, Error> {
        let metadata = fs::symlink_metadata(&path)
            .context(ReadSnafu { path: &path })?;
        Ok(Self {
            directory: metadata.is_dir()
                || (metadata.is_symlink() && path.is_dir()),
            symlink: metadata.is_symlink(),
            path,
        })
    }
}

fn _directory(path: &Path) -> Result<PathBuf, Error> {
    file_tree::directory(path).context(OpenSnafu { path })
}
