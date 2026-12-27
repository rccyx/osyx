use super::{
    readout,
    search::{LIMIT, Search},
};
use crate::scan::{self, Node, Shared, Tree};
use ratatui::widgets::ListState;
use std::{
    cmp::Reverse,
    ffi::OsStr,
    path::{Path, PathBuf},
    sync::Arc,
};
use tui::Movement;

pub struct Browser {
    pub current: usize,
    pub rows: Vec<usize>,
    pub selection: ListState,
    pub query: String,
    pub editing: bool,
    pub largest: bool,
    pub apparent: bool,
    _tree: Shared,
    _search: Option<Search>,
    _revision: u64,
}

struct Target {
    _directory: bool,
    _boundary: bool,
    _parent: Option<usize>,
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct Rank<'a> {
    _size: Reverse<u64>,
    _name: Option<&'a OsStr>,
}

struct Ranking<'a> {
    _tree: &'a Tree,
    _apparent: bool,
}

impl Browser {
    pub fn new(tree: Shared) -> Self {
        Self {
            current: 0,
            rows: Vec::new(),
            selection: ListState::default(),
            query: String::new(),
            editing: false,
            largest: false,
            apparent: false,
            _tree: tree,
            _search: None,
            _revision: u64::MAX,
        }
    }

    pub fn shared(&self) -> Shared {
        Arc::clone(&self._tree)
    }

    pub fn selected(&self) -> Option<usize> {
        self.rows.get(self.selection.selected()?).copied()
    }

    pub fn path(&self, index: usize) -> PathBuf {
        scan::lock(&self._tree).path(index)
    }

    // a search hit or a listed file opens its parent with it selected,
    // a separate mount comes back as a path to scan on its own
    pub fn enter(&mut self) -> Option<PathBuf> {
        let index = self.selected()?;
        let target = self._target(index)?;
        if target._directory && target._boundary {
            return Some(self.path(index));
        }
        if target._directory {
            self.current = index;
            self.reset();
            return None;
        }
        if !self.largest && self.query.is_empty() {
            return None;
        }
        self.current = target._parent?;
        self.reset();
        self.selection
            .select(self.rows.iter().position(|row| *row == index));
        None
    }

    // above the scan root there's nothing scanned, so the caller rescans
    // from the parent directory
    pub fn parent(&mut self) -> Option<PathBuf> {
        let parent = scan::lock(&self._tree).parent(self.current);
        if let Some(parent) = parent {
            self.current = parent;
            self.reset();
            return None;
        }
        self.path(self.current).parent().map(Path::to_path_buf)
    }

    pub fn navigate(&mut self, forward: bool) {
        tui::navigate(
            &mut self.selection,
            Movement {
                count: self.rows.len(),
                forward,
                wrap: false,
            },
        );
    }

    pub fn reset(&mut self) {
        self.query.clear();
        self.editing = false;
        self.largest = false;
        self._search = None;
        self.rebuild();
    }

    pub fn search(&mut self) {
        self.query.clear();
        self.editing = true;
        self.largest = false;
        self._search =
            Some(Search::start(self.shared(), self.current));
        self.rebuild();
    }

    pub fn refine(&mut self) {
        if let Some(search) = &mut self._search {
            search.refine(&self.query);
        }
        self.rebuild();
    }

    pub fn clear(&mut self) {
        self.query.clear();
        self.editing = false;
        self._search = None;
        self.rebuild();
    }

    pub fn rank(&mut self) {
        self.query.clear();
        self._search = None;
        self.largest = !self.largest;
        self.rebuild();
    }

    pub fn grown(&self) -> bool {
        scan::lock(&self._tree).revision() != self._revision
    }

    pub fn searched(&mut self) -> bool {
        self._search.as_mut().is_some_and(Search::tick)
    }

    pub fn rebuild(&mut self) {
        let shared = self.shared();
        let tree = scan::lock(&shared);
        let selected = self.selected();
        self.rows = self._collect(&tree);
        self._revision = tree.revision();
        drop(tree);
        let position = selected
            .and_then(|selected| {
                self.rows.iter().position(|row| *row == selected)
            })
            .or_else(|| (!self.rows.is_empty()).then_some(0));
        self.selection.select(position);
    }

    fn _target(&self, index: usize) -> Option<Target> {
        let tree = scan::lock(&self._tree);
        let node = tree.node(index)?;
        Some(Target {
            _directory: node.directory,
            _boundary: node.boundary,
            _parent: tree.parent(index),
        })
    }

    fn _collect(&self, tree: &Tree) -> Vec<usize> {
        if !self.query.is_empty()
            && let Some(search) = &self._search
        {
            return search.matches();
        }
        let ranking = Ranking {
            _tree: tree,
            _apparent: self.apparent,
        };
        if self.largest {
            return ranking._largest(self.current);
        }
        let mut rows = tree.children(self.current).to_vec();
        rows.sort_unstable_by_key(|index| ranking._rank(*index));
        rows
    }
}

impl<'a> Ranking<'a> {
    // walks only the subtree, then picks the top files without sorting
    // every file under it
    fn _largest(&self, root: usize) -> Vec<usize> {
        let rank = |index: &usize| self._rank(*index);
        let mut files = _files(self._tree, root);
        if files.len() > LIMIT {
            files.select_nth_unstable_by_key(LIMIT, rank);
            files.truncate(LIMIT);
        }
        files.sort_unstable_by_key(rank);
        files
    }

    // biggest first, ties broken by name
    fn _rank(&self, index: usize) -> Rank<'a> {
        let node = self._tree.node(index);
        Rank {
            _size: Reverse(node.map_or(0, |node| {
                readout::size(node, self._apparent)
            })),
            _name: node.map(|node| &*node.name),
        }
    }
}

fn _files(tree: &Tree, root: usize) -> Vec<usize> {
    let mut files = Vec::new();
    let mut pending = vec![root];
    while let Some(index) = pending.pop() {
        for child in tree.children(index) {
            let node = tree.node(*child);
            pending
                .extend(node.is_some_and(_descend).then_some(*child));
            files.extend(node.is_some_and(_file).then_some(*child));
        }
    }
    files
}

const fn _descend(node: &Node) -> bool {
    node.directory && !node.boundary
}

const fn _file(node: &Node) -> bool {
    !node.directory && !node.symlink && !node.boundary
}
