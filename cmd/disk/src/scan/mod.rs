use dua_core::{DirectoryId, Entry, Options, Order};
use error::{
    BoundariesSnafu, ReadSnafu, RootSnafu, UnmeasuredSnafu, WalkSnafu,
};
use snafu::ResultExt;
use std::{
    collections::HashSet,
    fs,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread,
};
use tree::Record;

pub use error::Error;
pub use tree::{Node, Span, Tree};

mod error;
#[cfg(test)]
#[path = "../../tests/unit/scan.rs"]
mod tests;
mod tree;

pub type Shared = Arc<Mutex<Tree>>;

pub enum Event {
    Unreadable(Error),
    Failed(Error),
    Finished,
}

pub struct Scan {
    pub events: Receiver<Event>,
    pub tree: Shared,
    _cancel: Arc<AtomicBool>,
}

struct Worker {
    _tree: Shared,
    _cancel: Arc<AtomicBool>,
    _events: Sender<Event>,
}

struct Scope {
    _device: u64,
    _mounts: HashSet<PathBuf>,
}

// big enough that locking is noise next to the walk, small enough that
// the browser sees the tree grow every frame
const BATCH: usize = 4096;

// a panic aborts the process, so a poisoned lock can't be observed here,
// and taking the inner value keeps this path free of unwrap
pub fn lock(tree: &Mutex<Tree>) -> MutexGuard<'_, Tree> {
    tree.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Scan {
    pub fn start(root: PathBuf) -> Self {
        let tree = Arc::new(Mutex::new(Tree::new(root.clone())));
        let cancel = Arc::new(AtomicBool::new(false));
        let (sender, events) = mpsc::channel();
        let worker = Worker {
            _tree: Arc::clone(&tree),
            _cancel: Arc::clone(&cancel),
            _events: sender,
        };
        thread::spawn(move || _run(&worker, &root));
        Self {
            events,
            tree,
            _cancel: cancel,
        }
    }
}

impl Drop for Scan {
    fn drop(&mut self) {
        self._cancel.store(true, Ordering::Relaxed);
    }
}

impl Scope {
    fn _read(root: &Path) -> Result<Self, Error> {
        let device = fs::metadata(root)
            .context(RootSnafu { path: root })?
            .dev();
        let mounts = crate::filesystem::mounts()
            .context(BoundariesSnafu)?
            .into_iter()
            .map(|mount| mount.target)
            .collect();
        Ok(Self {
            _device: device,
            _mounts: mounts,
        })
    }

    // an entry without metadata can't be shown to share the root's
    // device, so it's treated as another mount and never entered
    fn _boundary(&self, entry: &Entry) -> bool {
        if entry.depth == 0 {
            return false;
        }
        let device = entry
            .metadata
            .as_ref()
            .and_then(|metadata| metadata.as_ref().ok())
            .map(MetadataExt::dev);
        device != Some(self._device)
            || (entry.file_type.is_dir()
                && self._mounts.contains(&entry.path()))
    }
}

// a closed channel means the browser is gone, nobody is left to tell
fn _run(worker: &Worker, root: &Path) {
    if let Err(error) = _walk(worker, root) {
        let _sent = worker._events.send(Event::Failed(error));
    }
    let _sent = worker._events.send(Event::Finished);
}

fn _walk(worker: &Worker, root: &Path) -> Result<(), Error> {
    let scope = Arc::new(Scope::_read(root)?);
    let boundaries = Arc::clone(&scope);
    let stopping = Arc::clone(&worker._cancel);
    let threads = thread::available_parallelism()
        .map_or(1, |threads| threads.get().min(4));
    let walk = dua_core::walk(
        root,
        threads,
        Order::ParentFirst,
        Options::default(),
        move |entry| {
            !stopping.load(Ordering::Relaxed)
                && !boundaries._boundary(entry)
        },
    );
    let mut batch = Vec::with_capacity(BATCH);
    for entry in walk {
        if worker._cancel.load(Ordering::Relaxed) {
            return Ok(());
        }
        let record = entry
            .context(WalkSnafu)
            .and_then(|entry| _record(entry, &scope));
        match record {
            Ok(record) => batch.push(record),
            Err(error) => _report(worker, error),
        }
        if batch.len() == BATCH {
            _flush(worker, &mut batch);
        }
    }
    _flush(worker, &mut batch);
    Ok(())
}

fn _record(mut entry: Entry, scope: &Scope) -> Result<Record, Error> {
    let boundary = scope._boundary(&entry);
    let metadata = match entry.metadata.take() {
        Some(Ok(metadata)) => metadata,
        Some(Err(source)) => {
            return Err(source)
                .context(ReadSnafu { path: entry.path() });
        }
        None => return UnmeasuredSnafu { path: entry.path() }.fail(),
    };
    Ok(Record {
        name: entry.file_name,
        parent: entry.parent_directory_id.map(DirectoryId::index),
        directory: entry.directory_id.map(DirectoryId::index),
        metadata,
        boundary,
    })
}

fn _flush(worker: &Worker, batch: &mut Vec<Record>) {
    let mut tree = lock(&worker._tree);
    for record in batch.drain(..) {
        if let Err(error) = tree.insert(record) {
            _report(worker, error);
        }
    }
}

fn _report(worker: &Worker, error: Error) {
    let event = if error.denied() {
        Event::Unreadable(error)
    } else {
        Event::Failed(error)
    };
    let _sent = worker._events.send(event);
}
