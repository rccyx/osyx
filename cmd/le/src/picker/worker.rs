use super::{
    Error,
    error::{CurrentDirSnafu, WorkerEndedSnafu},
};
use crate::envfile::{self, Bindings};
use snafu::{OptionExt, ResultExt};
use std::{
    env,
    fmt::Display,
    os::unix::ffi::OsStringExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, JoinHandle},
};

pub(super) struct Worker {
    pub messages: Receiver<Message>,
    _requests: Option<Sender<Vec<PathBuf>>>,
    _cancel: Arc<AtomicBool>,
    _thread: Option<JoinHandle<()>>,
}

pub(super) enum Message {
    Scan(Result<Scan, Error>),
    Preview {
        paths: Vec<PathBuf>,
        bindings: Result<Bindings, envfile::Error>,
    },
}

pub(super) struct Scan {
    pub root: PathBuf,
    pub files: Vec<PathBuf>,
    pub warning: Option<String>,
}

struct Channels {
    requests: Receiver<Vec<PathBuf>>,
    results: Sender<Message>,
}

impl Worker {
    pub fn start() -> Self {
        let (requests, receiver) = mpsc::channel();
        let (sender, messages) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let stopping = Arc::clone(&cancel);
        let thread = thread::spawn(move || {
            _run(
                Channels {
                    requests: receiver,
                    results: sender,
                },
                &stopping,
            );
        });
        Self {
            messages,
            _requests: Some(requests),
            _cancel: cancel,
            _thread: Some(thread),
        }
    }

    pub fn preview(&self, paths: Vec<PathBuf>) -> Result<(), Error> {
        let requests =
            self._requests.as_ref().context(WorkerEndedSnafu)?;
        requests.send(paths).ok().context(WorkerEndedSnafu)
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self._cancel.store(true, Ordering::Relaxed);
        self._requests.take();
        if let Some(thread) = self._thread.take() {
            let _joined = thread.join();
        }
    }
}

fn _run(channels: Channels, cancel: &AtomicBool) {
    let Channels { requests, results } = channels;
    let scan = _scan(cancel);
    if results.send(Message::Scan(scan)).is_err() {
        return;
    }
    while let Ok(first) = requests.recv() {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        // only the newest request matters, older ones are stale
        let paths = requests.try_iter().last().unwrap_or(first);
        let bindings = envfile::load(&paths);
        if results.send(Message::Preview { paths, bindings }).is_err()
        {
            return;
        }
    }
}

fn _scan(cancel: &AtomicBool) -> Result<Scan, Error> {
    let root = _root()?;
    let mut files = Vec::new();
    let mut warning = None;
    for entry in file_tree::walk_pruned(&root, |entry| {
        entry.depth() == 0
            || !_pruned(entry.path())
            || !entry.file_type().is_some_and(|kind| kind.is_dir())
    }) {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        // one unreadable directory shouldn't hide the rest of the tree
        let Ok(entry) =
            entry.map_err(|error| _note(&mut warning, &error))
        else {
            continue;
        };
        let file =
            entry.file_type().is_some_and(|kind| kind.is_file());
        if file && _env_path(entry.path()) {
            files.push(entry.into_path());
        }
    }
    files.sort_unstable();
    Ok(Scan {
        root,
        files,
        warning,
    })
}

fn _note(warning: &mut Option<String>, error: &impl Display) {
    warning
        .get_or_insert_with(|| format!("Incomplete scan · {error}"));
}

// the git root when there is one, so a subdirectory still finds every file
fn _root() -> Result<PathBuf, Error> {
    let cwd = env::current_dir().context(CurrentDirSnafu)?;
    let git = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .stderr(Stdio::null())
        .output();
    let Ok(output) = git else {
        return Ok(cwd);
    };
    if !output.status.success() {
        return Ok(cwd);
    }
    let mut bytes = output.stdout;
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    Ok(PathBuf::from(std::ffi::OsString::from_vec(bytes)))
}

fn _pruned(path: &Path) -> bool {
    matches!(
        path.file_name().and_then(|name| name.to_str()),
        Some(
            ".git"
                | "node_modules"
                | "target"
                | ".venv"
                | "venv"
                | "dist"
                | "build"
        )
    )
}

fn _env_path(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "env")
        || path.file_name().is_some_and(|name| {
            name == ".env"
                || name
                    .as_encoded_bytes()
                    .windows(b".env.".len())
                    .any(|part| part == b".env.")
        })
}
