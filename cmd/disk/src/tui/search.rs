use crate::scan::{self, Shared};
use nucleo::{
    Config, Injector, Nucleo,
    pattern::{CaseMatching, Normalization},
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

pub struct Search {
    _matcher: Nucleo<usize>,
    _cancel: Arc<AtomicBool>,
}

struct Feed {
    _tree: Shared,
    _base: usize,
    _injector: Injector<usize>,
    _cancel: Arc<AtomicBool>,
}

struct Pending {
    _index: usize,
    _path: String,
}

struct Indexed<'a> {
    _index: usize,
    _path: &'a str,
}

struct Visit<'a> {
    _parent: &'a str,
    _found: Found,
}

struct Found {
    _index: usize,
    _name: String,
    _descend: bool,
}

pub const LIMIT: usize = 1000;

impl Search {
    // indexes everything below base, relative to it, on its own thread
    pub fn start(tree: Shared, base: usize) -> Self {
        let matcher = Nucleo::new(
            Config::DEFAULT.match_paths(),
            Arc::new(|| {}),
            Some(2),
            1,
        );
        let cancel = Arc::new(AtomicBool::new(false));
        let feed = Feed {
            _tree: tree,
            _base: base,
            _injector: matcher.injector(),
            _cancel: Arc::clone(&cancel),
        };
        thread::spawn(move || _index(&feed));
        Self {
            _matcher: matcher,
            _cancel: cancel,
        }
    }

    pub fn refine(&mut self, query: &str) {
        self._matcher.pattern.reparse(
            0,
            query,
            CaseMatching::Smart,
            Normalization::Smart,
            false,
        );
    }

    pub fn tick(&mut self) -> bool {
        self._matcher.tick(10).changed
    }

    pub fn matches(&self) -> Vec<usize> {
        let snapshot = self._matcher.snapshot();
        let count = snapshot
            .matched_item_count()
            .min(u32::try_from(LIMIT).unwrap_or(u32::MAX));
        snapshot
            .matched_items(..count)
            .map(|item| *item.data)
            .collect()
    }
}

impl Drop for Search {
    fn drop(&mut self) {
        self._cancel.store(true, Ordering::Relaxed);
    }
}

// each directory holds the lock just long enough to copy its children,
// so neither the scan nor a frame waits on the whole index
fn _index(feed: &Feed) {
    let mut pending = vec![Pending {
        _index: feed._base,
        _path: String::new(),
    }];
    while let Some(directory) = pending.pop() {
        if feed._cancel.load(Ordering::Relaxed) {
            return;
        }
        let parent = directory._path;
        let below = _children(feed, directory._index)
            .into_iter()
            .filter_map(|found| {
                _visit(
                    feed,
                    Visit {
                        _parent: &parent,
                        _found: found,
                    },
                )
            });
        pending.extend(below);
    }
}

// indexes one child and hands it back when it's a directory to enter
fn _visit(feed: &Feed, visit: Visit<'_>) -> Option<Pending> {
    let Visit {
        _parent: parent,
        _found: found,
    } = visit;
    let path = if parent.is_empty() {
        found._name
    } else {
        format!("{parent}/{}", found._name)
    };
    _inject(
        &feed._injector,
        &Indexed {
            _index: found._index,
            _path: &path,
        },
    );
    found._descend.then_some(Pending {
        _index: found._index,
        _path: path,
    })
}

fn _children(feed: &Feed, index: usize) -> Vec<Found> {
    let tree = scan::lock(&feed._tree);
    tree.children(index)
        .iter()
        .filter_map(|child| {
            let node = tree.node(*child)?;
            Some(Found {
                _index: *child,
                _name: node.name.to_string_lossy().into_owned(),
                _descend: node.directory && !node.boundary,
            })
        })
        .collect()
}

fn _inject(injector: &Injector<usize>, entry: &Indexed<'_>) {
    injector.push(entry._index, |_, columns| {
        if let Some(column) = columns.first_mut() {
            *column = entry._path.into();
        }
    });
}
