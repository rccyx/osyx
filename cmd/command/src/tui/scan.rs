use super::{
    error::{Error, SearchSnafu},
    pane::Node,
};
use nucleo::{Injector, Utf32String};
use snafu::ResultExt;
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, JoinHandle},
};

pub(super) struct Scan {
    pub errors: Receiver<Error>,
    _cancel: Arc<AtomicBool>,
    _thread: Option<JoinHandle<()>>,
}

pub(super) struct Search {
    pub root: PathBuf,
    pub directories: bool,
    pub injector: Injector<Node>,
}

struct Walk {
    search: Search,
    errors: Sender<Error>,
    stopping: Arc<AtomicBool>,
}

impl Scan {
    pub fn start(search: Search) -> Self {
        let cancel = Arc::new(AtomicBool::new(false));
        let (errors, receiver) = mpsc::channel();
        let walk = Walk {
            search,
            errors,
            stopping: Arc::clone(&cancel),
        };
        let thread = thread::spawn(move || _walk(&walk));
        Self {
            errors: receiver,
            _cancel: cancel,
            _thread: Some(thread),
        }
    }
}

impl Drop for Scan {
    fn drop(&mut self) {
        self._cancel.store(true, Ordering::Relaxed);
        if let Some(thread) = self._thread.take() {
            let _joined = thread.join();
        }
    }
}

// a closed error channel means the pane stopped listening, so the
// failure has nowhere left to go
fn _walk(walk: &Walk) {
    let Walk {
        search,
        errors,
        stopping,
    } = walk;
    let entries = file_tree::walk(&search.root)
        .take_while(|_| !stopping.load(Ordering::Relaxed));
    for entry in entries {
        let node = entry
            .context(SearchSnafu)
            .and_then(|entry| Node::read(entry.into_path()));
        match node {
            Ok(node) => _push(search, node),
            Err(error) => drop(errors.send(error)),
        }
    }
}

fn _push(search: &Search, node: Node) {
    let root = &search.root;
    if node.path == *root || (search.directories && !node.directory) {
        return;
    }
    search.injector.push(node, |node, columns| {
        if let Some(column) = columns.first_mut() {
            *column = _column(&node.path, root);
        }
    });
}

fn _column(path: &Path, root: &Path) -> Utf32String {
    crate::path::label(path.strip_prefix(root).unwrap_or(path)).into()
}
