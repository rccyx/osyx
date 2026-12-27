use super::{
    _announce, _lock, _reply, TICK,
    encode::{self, Recording},
    error::{
        AcceptSnafu, BusySnafu, Error, ListenSnafu, PanickedSnafu,
        RemoveSnafu, SignalSnafu,
    },
};
use crate::{cli::Args, desktop, report, source};
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use snafu::{IntoError, OptionExt, ResultExt};
use std::{
    fs,
    io::{self, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};

struct Merge {
    encoded: Result<Option<Recording>, Error>,
    captured: Result<(), Error>,
    stopped: bool,
}

pub(super) fn run(args: Args, directory: &Path) -> Result<(), Error> {
    let lock = _lock(directory)?.context(BusySnafu)?;
    let socket = directory.join("stop.sock");
    _remove(&socket)?;
    let listener = UnixListener::bind(&socket)
        .context(ListenSnafu { path: &socket })?;
    listener
        .set_nonblocking(true)
        .context(ListenSnafu { path: &socket })?;
    let stop = Arc::new(AtomicBool::new(false));
    _signals(&stop)?;
    let flag = Arc::clone(&stop);
    let stopper = thread::spawn(move || _listen(&listener, &flag));
    let recorded = _record(args, &stop);
    stop.store(true, Ordering::Relaxed);
    // the panic hook already wrote the message to the worker log
    let client = stopper.join().ok().context(PanickedSnafu {
        thread: "stop listener",
    })??;
    fs::remove_file(&socket)
        .context(RemoveSnafu { path: &socket })?;
    drop(lock);
    if let Some(stream) = client {
        _answer(stream, &recorded);
    }
    let Some(recording) = recorded? else {
        return _reply("cancelled");
    };
    _finish(&recording);
    Ok(())
}

fn _remove(path: &Path) -> Result<(), Error> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Ok(())
        }
        Err(error) => Err(RemoveSnafu { path }.into_error(error)),
    }
}

fn _signals(stop: &Arc<AtomicBool>) -> Result<(), Error> {
    for signal in [SIGTERM, SIGINT, SIGHUP] {
        // the id only matters for unregistering, which never happens
        let _id =
            signal_hook::flag::register(signal, Arc::clone(stop))
                .context(SignalSnafu)?;
    }
    Ok(())
}

fn _listen(
    listener: &UnixListener,
    stop: &AtomicBool,
) -> Result<Option<UnixStream>, Error> {
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((socket, _)) => {
                stop.store(true, Ordering::Relaxed);
                return Ok(Some(socket));
            }
            Err(error)
                if error.kind() == io::ErrorKind::WouldBlock =>
            {
                thread::sleep(TICK);
            }
            Err(error) => {
                stop.store(true, Ordering::Relaxed);
                return Err(AcceptSnafu.into_error(error));
            }
        }
    }
    Ok(None)
}

fn _record(
    args: Args,
    stop: &AtomicBool,
) -> Result<Option<Recording>, Error> {
    thread::scope(|scope| {
        let (tx, rx) = mpsc::sync_channel(2);
        let feed = source::Feed {
            stop,
            tx,
            region: args.target.is_some(),
        };
        let capture = scope.spawn(move || source::run(feed));
        let encoded = encode::run(encode::Request {
            args,
            stop,
            rx: &rx,
        });
        let stopped = stop.swap(true, Ordering::Relaxed);
        drop(rx);
        let captured = capture
            .join()
            .ok()
            .context(PanickedSnafu { thread: "capture" })
            .and_then(|captured| captured.map_err(Error::from));
        _merge(Merge {
            encoded,
            captured,
            stopped,
        })
    })
}

fn _merge(merge: Merge) -> Result<Option<Recording>, Error> {
    let Merge {
        encoded,
        captured,
        stopped,
    } = merge;
    let Err(failure) = captured else {
        return encoded;
    };
    match encoded {
        Ok(Some(mut recording))
            if !stopped && recording.interrupted.is_none() =>
        {
            recording.interrupted = Some(failure);
            Ok(Some(recording))
        }
        Ok(None) => Err(failure),
        // the recording already ended or failed on its own, so the
        // capture failure is secondary and only lands in the log
        encoded => {
            eprintln!("capture: {}", report::chain(&failure));
            encoded
        }
    }
}

// the stopping process waits for this line, and if it's gone there's
// no one left to tell
fn _answer(
    mut stream: UnixStream,
    recorded: &Result<Option<Recording>, Error>,
) {
    let reply = match recorded {
        Ok(_) => "ok\n".to_owned(),
        Err(error) => format!("{}\n", report::chain(error)),
    };
    if let Err(error) = stream.write_all(reply.as_bytes()) {
        eprintln!("stop reply: {error}");
    }
}

fn _finish(recording: &Recording) {
    let Recording { path, interrupted } = recording;
    match interrupted {
        Some(error) => {
            let chain = report::chain(error);
            eprintln!("recording interrupted: {chain}");
            let body = format!("{}\n{chain}", path.display());
            _announce("recording interrupted", &body);
        }
        None => _announce("recording saved", &path.to_string_lossy()),
    }
    if let Err(error) = desktop::clipboard(path) {
        eprintln!("clipboard: {}", report::chain(&error));
    }
}
