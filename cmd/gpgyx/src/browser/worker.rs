use super::{Detail, Error, error::WorkerSnafu};
use crate::{
    config::Config,
    files::{self, Job},
    gpg::{self, Credentials, Gpg, Mode},
};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, JoinHandle},
};

pub enum Operation {
    Batch(Batch),
    Inspect(PathBuf),
    View(PathBuf),
    Keys,
    Default(String),
}

// the operations that walk a list and report progress per item
pub enum Batch {
    Encrypt {
        jobs: Vec<Job>,
        mode: Mode,
    },
    Decrypt(Vec<files::Restore>),
    Sign {
        paths: Vec<PathBuf>,
        fingerprint: String,
    },
    Verify(Vec<PathBuf>),
}

pub enum Outcome {
    Results(Vec<String>),
    Detail {
        title: &'static str,
        content: Detail,
    },
    Keys(Vec<gpg::Key>),
    Default(String),
}

pub struct Worker {
    pub progress: Receiver<String>,
    _result: Receiver<Result<Outcome, Error>>,
    _thread: Option<JoinHandle<()>>,
    _cancel: Arc<AtomicBool>,
}

struct Execution<'a> {
    _operation: Operation,
    _progress: &'a Sender<String>,
}

#[derive(Clone, Copy)]
struct Context<'a, 'gpg> {
    _gpg: &'a Gpg<'gpg>,
    _progress: &'a Sender<String>,
}

struct Queue<'a, 'gpg, T> {
    _context: Context<'a, 'gpg>,
    _items: &'a [T],
}

impl Worker {
    pub fn start(operation: Operation) -> Self {
        let (progress, messages) = mpsc::channel();
        let (sender, result) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let stopping = Arc::clone(&cancel);
        let thread = thread::spawn(move || {
            let gpg = Gpg::new(Credentials::default(), &stopping);
            let execution = Execution {
                _operation: operation,
                _progress: &progress,
            };
            // the browser may have quit already, nobody's left to tell
            let _sent = sender.send(_execute(&gpg, execution));
        });
        Self {
            progress: messages,
            _result: result,
            _thread: Some(thread),
            _cancel: cancel,
        }
    }

    pub fn finish(&self) -> Option<Result<Outcome, Error>> {
        match self._result.try_recv() {
            Ok(result) => Some(result),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                Some(WorkerSnafu.fail())
            }
        }
    }

    pub fn stop(&self) {
        self._cancel.store(true, Ordering::Relaxed);
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.stop();
        // a panic already surfaced as a disconnected result channel
        if let Some(thread) = self._thread.take() {
            let _joined = thread.join();
        }
    }
}

fn _execute(
    gpg: &Gpg<'_>,
    execution: Execution<'_>,
) -> Result<Outcome, Error> {
    let Execution {
        _operation: operation,
        _progress: progress,
    } = execution;
    match operation {
        Operation::Batch(batch) => {
            let context = Context {
                _gpg: gpg,
                _progress: progress,
            };
            _batch(context, batch)
        }
        Operation::Inspect(path) => Ok(Outcome::Detail {
            title: "OpenPGP",
            content: Detail::Text(
                files::inspect(gpg, &path)?.to_owned(),
            ),
        }),
        Operation::View(path) => Ok(Outcome::Detail {
            title: "Decrypted preview",
            content: Detail::Preview(files::view(gpg, &path)?),
        }),
        Operation::Keys => Ok(Outcome::Keys(gpg::list(gpg)?)),
        Operation::Default(fingerprint) => {
            _default(gpg, &fingerprint)
        }
    }
}

fn _batch(
    context: Context<'_, '_>,
    batch: Batch,
) -> Result<Outcome, Error> {
    let gpg = context._gpg;
    match batch {
        Batch::Encrypt { jobs, mode } => _queue(
            &Queue {
                _context: context,
                _items: &jobs,
            },
            |job| {
                files::encrypt(
                    gpg,
                    files::Encryption { job, mode: &mode },
                )?;
                Ok(job.output.display().to_string())
            },
        ),
        Batch::Decrypt(jobs) => _queue(
            &Queue {
                _context: context,
                _items: &jobs,
            },
            |job| Ok(files::decrypt(gpg, job)?.display().to_string()),
        ),
        Batch::Sign { paths, fingerprint } => _queue(
            &Queue {
                _context: context,
                _items: &paths,
            },
            |path| {
                let signing = files::Signing {
                    path,
                    signer: Some(&fingerprint),
                    clear: false,
                };
                Ok(files::sign(gpg, signing)?.display().to_string())
            },
        ),
        Batch::Verify(paths) => _queue(
            &Queue {
                _context: context,
                _items: &paths,
            },
            |path| {
                let verification = files::Verification {
                    signature: path,
                    source: None,
                };
                Ok(files::verify(gpg, verification)?)
            },
        ),
    }
}

fn _default(
    gpg: &Gpg<'_>,
    fingerprint: &str,
) -> Result<Outcome, Error> {
    let recipient = gpg::Recipient {
        fingerprint,
        local: true,
    };
    let key = gpg::recipient(&gpg::list(gpg)?, recipient)?;
    gpg.proceed()?;
    Config::save(&key)?;
    Ok(Outcome::Default(key.fingerprint))
}

fn _queue<T>(
    queue: &Queue<'_, '_, T>,
    mut apply: impl FnMut(&T) -> Result<String, Error>,
) -> Result<Outcome, Error> {
    let Queue {
        _context: context,
        _items: items,
    } = *queue;
    let Context {
        _gpg: gpg,
        _progress: progress,
    } = context;
    let mut results = Vec::new();
    for (index, item) in items.iter().enumerate() {
        gpg.proceed()?;
        let count = index.saturating_add(1);
        // progress is cosmetic, a closed browser just stops listening
        let _sent = progress
            .send(format!("{count} / {} · x cancels", items.len()));
        results.push(apply(item)?);
    }
    gpg.proceed()?;
    Ok(Outcome::Results(results))
}
