mod encode;
mod error;
mod picker;
mod selection;
mod sound;
mod worker;

pub use error::Error;

use crate::{cli::Args, desktop, report};
use error::{
    ConnectSnafu, DirectorySnafu, ExecutableSnafu, FailedSnafu,
    LockFileSnafu, LockSnafu, LogSnafu, PipeSnafu, ReplySnafu,
    RuntimeDirSnafu, SpawnSnafu, StartFailedSnafu, StartupSnafu,
    StdoutSnafu, WaitSnafu,
};
use nix::{
    errno::Errno,
    fcntl::{Flock, FlockArg},
};
use snafu::{IntoError, OptionExt, ResultExt, ensure};
use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::{
        fs::{DirBuilderExt, OpenOptionsExt},
        net::UnixStream,
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
struct Recorder<'a> {
    path: &'a Path,
    directory: &'a Path,
}

const WORKER: &str = "OSYX_RECORD_WORKER";
const TICK: Duration = Duration::from_millis(10);
const CONNECT: Duration = Duration::from_secs(5);

pub fn run(args: Args) -> Result<(), Error> {
    let directory = _directory()?;
    if env::var_os(WORKER).is_some() {
        let recorded = worker::run(args, &directory);
        if let Err(error) = &recorded {
            _announce("recording error", &report::chain(error));
        }
        return recorded;
    }
    // the probe lock drops right here, which leaves it free for the
    // worker this process is about to start
    let idle = _lock(&directory)?.is_some();
    if idle {
        _start(args, &directory)
    } else {
        _stop(&directory)
    }
}

fn _directory() -> Result<PathBuf, Error> {
    let runtime =
        env::var_os("XDG_RUNTIME_DIR").context(RuntimeDirSnafu)?;
    let directory = PathBuf::from(runtime).join("record");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&directory)
        .context(DirectorySnafu { path: &directory })?;
    Ok(directory)
}

fn _lock(directory: &Path) -> Result<Option<Flock<File>>, Error> {
    let path = directory.join("record.lock");
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(&path)
        .context(LockFileSnafu { path: &path })?;
    match Flock::lock(file, FlockArg::LockExclusiveNonblock) {
        Ok(lock) => Ok(Some(lock)),
        Err((_, Errno::EWOULDBLOCK)) => Ok(None),
        Err((_, error)) => Err(LockSnafu { path }.into_error(error)),
    }
}

fn _start(args: Args, directory: &Path) -> Result<(), Error> {
    let Some(devices) = selection::select(args)? else {
        return Ok(());
    };
    let log = directory.join("record.log");
    let stderr = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(&log)
        .context(LogSnafu { path: &log })?;
    let mut command =
        Command::new(env::current_exe().context(ExecutableSnafu)?);
    selection::forward(&mut command, &devices);
    let mut child = command
        .args(env::args_os().skip(1))
        .env(WORKER, "1")
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::from(stderr))
        .spawn()
        .context(SpawnSnafu)?;
    let mut response = String::new();
    BufReader::new(child.stdout.take().context(PipeSnafu)?)
        .read_line(&mut response)
        .context(StartupSnafu)?;
    if response.trim() == "ready" {
        return Ok(());
    }
    let status = child.wait().context(WaitSnafu)?;
    ensure!(status.success(), StartFailedSnafu { log });
    Ok(())
}

fn _stop(directory: &Path) -> Result<(), Error> {
    let path = directory.join("stop.sock");
    let recorder = Recorder {
        path: &path,
        directory,
    };
    let Some(mut socket) = _connect(recorder)? else {
        return Ok(());
    };
    let mut reply = String::new();
    socket.read_to_string(&mut reply).context(ReplySnafu)?;
    let reply = reply.trim();
    ensure!(reply == "ok", FailedSnafu { reply });
    Ok(())
}

// none means the worker finished on its own while we waited
fn _connect(
    recorder: Recorder<'_>,
) -> Result<Option<UnixStream>, Error> {
    let Recorder { path, directory } = recorder;
    let start = Instant::now();
    loop {
        let error = match UnixStream::connect(path) {
            Ok(socket) => return Ok(Some(socket)),
            Err(error) => error,
        };
        if _lock(directory)?.is_some() {
            return Ok(None);
        }
        if start.elapsed() >= CONNECT {
            return Err(ConnectSnafu { path }.into_error(error));
        }
        thread::sleep(TICK);
    }
}

fn _reply(value: &str) -> Result<(), Error> {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{value}").context(StdoutSnafu)?;
    stdout.flush().context(StdoutSnafu)
}

// notifications are best effort, so a missing daemon only lands in the
// worker log
fn _announce(summary: &str, body: &str) {
    if let Err(error) = desktop::notify(summary, body) {
        eprintln!("notification: {}", report::chain(&error));
    }
}
