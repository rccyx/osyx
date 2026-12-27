use error::{
    CancelledSnafu, DiagnosticsSnafu, FailedSnafu, MissingKeySnafu,
    ReadSnafu, RecordsSnafu, SpawnSnafu, StreamedSnafu, WaitSnafu,
    WriterSnafu,
};
use snafu::{IntoError, ResultExt, ensure};
use std::{
    env,
    fs::File,
    io::{self, Read, Seek},
    process::{Child, ChildStdin, Command, ExitStatus, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};
use tempfile::NamedTempFile;

pub use error::Error;
pub use keys::{Key, Recipient, list, recipient, signer};
pub use message::{
    Decryption, Encrypt, Input, Mode, Signing, Verification, decrypt,
    encrypt, inspect, sign, verify,
};

mod error;
mod keys;
mod message;

#[cfg(test)]
#[path = "../../tests/unit/gpg.rs"]
mod tests;

// whatever fed GnuPG's stdin failed, kept whole so the chain survives
pub type Cause = Box<dyn std::error::Error + Send + Sync>;

#[derive(Clone, Copy, Default)]
pub struct Credentials {
    pub no_prompt: bool,
    pub passphrase_fd: Option<i32>,
}

pub struct Gpg<'a> {
    _credentials: Credentials,
    _cancel: &'a AtomicBool,
}

pub struct Status {
    _text: String,
    _diagnostics: String,
    _exit: ExitStatus,
}

struct Invocation {
    _command: Command,
    _records: NamedTempFile,
}

struct Stream<F> {
    _invocation: Invocation,
    _input: Option<F>,
}

struct Process<'a, F> {
    _child: &'a mut Child,
    _input: Option<F>,
    _cancel: &'a AtomicBool,
}

struct Finished {
    _exit: io::Result<ExitStatus>,
    _written: Option<thread::Result<Result<(), Cause>>>,
}

// status records and diagnostics only feed messages, a megabyte is plenty
const RECORD_LIMIT: u64 = 1024 * 1024;

const POLL: Duration = Duration::from_millis(15);

impl Gpg<'_> {
    pub const fn new(
        credentials: Credentials,
        cancel: &AtomicBool,
    ) -> Gpg<'_> {
        Gpg {
            _credentials: credentials,
            _cancel: cancel,
        }
    }

    pub fn cancelled(&self) -> bool {
        self._cancel.load(Ordering::Relaxed)
    }

    pub fn proceed(&self) -> Result<(), Error> {
        ensure!(!self.cancelled(), CancelledSnafu);
        Ok(())
    }

    fn _command(&self) -> Result<Invocation, Error> {
        let mut command = Command::new("gpg");
        command.args([
            "--batch",
            "--no-tty",
            "--no-auto-key-retrieve",
        ]);
        if let Some(fd) = self._credentials.passphrase_fd {
            command
                .args([
                    "--pinentry-mode",
                    "loopback",
                    "--passphrase-fd",
                ])
                .arg(fd.to_string());
        } else if self._credentials.no_prompt {
            command.args(["--pinentry-mode", "cancel"]);
        }
        // a script's stderr is no terminal, pinentry then finds its own
        if env::var_os("GPG_TTY").is_none()
            && let Ok(path) = nix::unistd::ttyname(io::stderr())
        {
            command.env("GPG_TTY", path);
        }
        let records = NamedTempFile::new().context(RecordsSnafu)?;
        command.arg("--status-file").arg(records.path());
        command.stdin(Stdio::null());
        Ok(Invocation {
            _command: command,
            _records: records,
        })
    }

    fn _run(&self, invocation: Invocation) -> Result<Status, Error> {
        self._stream(Stream {
            _invocation: invocation,
            _input: None::<fn(ChildStdin) -> Result<(), Cause>>,
        })
    }

    fn _stream<F>(&self, stream: Stream<F>) -> Result<Status, Error>
    where
        F: FnOnce(ChildStdin) -> Result<(), Cause> + Send,
    {
        let Stream {
            _invocation: invocation,
            _input: input,
        } = stream;
        let Invocation {
            _command: mut command,
            _records: mut records,
        } = invocation;
        self.proceed()?;
        let mut stderr =
            tempfile::tempfile().context(DiagnosticsSnafu)?;
        command.stderr(stderr.try_clone().context(DiagnosticsSnafu)?);
        if input.is_some() {
            command.stdin(Stdio::piped());
        }
        let mut child = command.spawn().context(SpawnSnafu)?;
        let finished = _supervise(Process {
            _child: &mut child,
            _input: input,
            _cancel: self._cancel,
        });
        self.proceed()?;
        let status = Status {
            _exit: finished._exit.context(WaitSnafu)?,
            _text: _read(records.as_file_mut())?,
            _diagnostics: _read(&mut stderr)?,
        };
        let Some(written) = finished._written else {
            return Ok(status);
        };
        let Err(source) = written.map_err(|_| WriterSnafu.build())?
        else {
            return Ok(status);
        };
        let gpg = status.check().err().map(Box::new);
        Err(StreamedSnafu { gpg }.into_error(source))
    }
}

impl Status {
    pub fn values(&self, tag: &str) -> impl Iterator<Item = &str> {
        self._text.lines().filter_map(move |line| {
            let line = line.strip_prefix("[GNUPG:] ")?;
            let (name, value) =
                line.split_once(' ').unwrap_or((line, ""));
            (name == tag).then_some(value)
        })
    }

    // NO_SECKEY also shows up on symmetric messages, where the
    // passphrase is what actually failed
    pub fn check(&self) -> Result<(), Error> {
        if self._exit.success() {
            return Ok(());
        }
        if let Some(key) = self.values("NO_SECKEY").next()
            && self.values("NEED_PASSPHRASE_SYM").next().is_none()
        {
            return MissingKeySnafu {
                key,
                diagnostics: &self._diagnostics,
            }
            .fail();
        }
        FailedSnafu {
            exit: self._exit,
            diagnostics: &self._diagnostics,
        }
        .fail()
    }
}

fn _supervise<F>(process: Process<'_, F>) -> Finished
where
    F: FnOnce(ChildStdin) -> Result<(), Cause> + Send,
{
    let Process {
        _child: child,
        _input: input,
        _cancel: cancel,
    } = process;
    let stdin = child.stdin.take();
    thread::scope(|scope| {
        let writer = input
            .zip(stdin)
            .map(|(write, stdin)| scope.spawn(move || write(stdin)));
        Finished {
            _exit: _wait(child, cancel),
            _written: writer.map(thread::ScopedJoinHandle::join),
        }
    })
}

// polling lets a cancel kill GnuPG mid-run instead of waiting it out
fn _wait(
    child: &mut Child,
    cancel: &AtomicBool,
) -> io::Result<ExitStatus> {
    loop {
        if cancel.load(Ordering::Relaxed) {
            // the kill races a natural exit, wait reports either way
            let _killed = child.kill();
            return child.wait();
        }
        if let Some(status) =
            child.try_wait().inspect_err(|_| _reap(child))?
        {
            return Ok(status);
        }
        thread::sleep(POLL);
    }
}

// try_wait failing leaves gpg unobservable, so it's killed and reaped
// and the try_wait error is what gets reported
fn _reap(child: &mut Child) {
    let _killed = child.kill();
    let _reaped = child.wait();
}

fn _read(file: &mut File) -> Result<String, Error> {
    file.rewind().context(ReadSnafu)?;
    let mut bytes = Vec::new();
    file.take(RECORD_LIMIT)
        .read_to_end(&mut bytes)
        .context(ReadSnafu)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}
