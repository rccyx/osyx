use super::error::{
    Error, InputClosedSnafu, InputSnafu, OutputSnafu, PollSnafu,
    RawModeSnafu, ReadSnafu, ReaderPanickedSnafu, ReaderSnafu,
    ResizeSnafu, ShowSnafu, SignalClosedSnafu, SignalSnafu,
    SizeSnafu, TtySnafu,
};
use bollard::{
    container::LogOutput,
    errors::Error::{self as DockerError, DockerResponseServerError},
};
use futures_util::{Stream, TryStreamExt};
use nix::{
    errno::Errno,
    poll::{PollFd, PollFlags, PollTimeout, poll},
};
use ratatui::{crossterm::terminal, layout::Size};
use snafu::{IntoError, ResultExt, ensure};
use std::{
    fs::File,
    io::Read,
    os::{fd::AsFd, unix::net::UnixStream},
    pin::Pin,
    thread,
};
use tokio::{
    io::{AsyncWrite, AsyncWriteExt},
    signal::unix::{SignalKind, signal},
    sync::mpsc,
};

pub(super) struct ShellTerminal {
    _tty: File,
}

pub(super) struct Relay<F> {
    pub input: Input,
    pub output: Output,
    pub resize: F,
}

type Input = Pin<Box<dyn AsyncWrite + Send>>;

type Output = Pin<
    Box<dyn Stream<Item = Result<LogOutput, DockerError>> + Send>,
>;

struct TtyRead {
    tty: File,
    stop: UnixStream,
}

enum Ready {
    Input,
    Stop,
    Idle,
}

const TTY: &str = "/dev/tty";

const READ_BUFFER: usize = 4096;

const INPUT_QUEUE: usize = 8;

impl ShellTerminal {
    pub fn open() -> Result<Self, Error> {
        let tty = File::open(TTY).context(TtySnafu)?;
        terminal::enable_raw_mode().context(RawModeSnafu)?;
        Ok(Self { _tty: tty })
    }

    pub async fn relay<F, Fut>(
        &self,
        relay: Relay<F>,
    ) -> Result<(), Error>
    where
        F: Fn(Size) -> Fut,
        Fut: Future<Output = Result<(), DockerError>>,
    {
        let Relay {
            input,
            output,
            resize,
        } = relay;
        let (cancel, stop) =
            UnixStream::pair().context(ReaderSnafu)?;
        let (sender, receiver) = mpsc::channel(INPUT_QUEUE);
        let tty = self._tty.try_clone().context(ReaderSnafu)?;
        let reader = TtyRead { tty, stop };
        let worker = thread::Builder::new()
            .spawn(move || _read_tty(reader, &sender))
            .context(ReaderSnafu)?;
        let result = tokio::select! {
            result = _show_output(output) => result,
            result = _write_input(receiver, input) => result,
            result = _resize(resize) => result,
        };
        drop(cancel);
        let read =
            worker.join().map_err(|_| ReaderPanickedSnafu.build())?;
        result.and(read)
    }
}

impl Drop for ShellTerminal {
    fn drop(&mut self) {
        // drop can't fail, so the best left to do is say so
        if let Err(error) = terminal::disable_raw_mode() {
            eprintln!("dkr: can't leave raw mode: {error}");
        }
    }
}

fn _read_tty(
    mut reader: TtyRead,
    sender: &mpsc::Sender<Vec<u8>>,
) -> Result<(), Error> {
    let mut buffer = [0; READ_BUFFER];
    loop {
        match _wait(&reader)? {
            Ready::Stop => return Ok(()),
            Ready::Idle => continue,
            Ready::Input => (),
        }
        let length =
            reader.tty.read(&mut buffer).context(ReadSnafu)?;
        // read never reports more than the buffer holds, an empty read
        // is end of input, and a closed queue means the relay already
        // ended, so either way there's nothing left to feed
        let bytes = buffer.get(..length).unwrap_or_default();
        if bytes.is_empty()
            || sender.blocking_send(bytes.to_vec()).is_err()
        {
            return Ok(());
        }
    }
}

fn _wait(reader: &TtyRead) -> Result<Ready, Error> {
    let mut descriptors = [
        PollFd::new(reader.tty.as_fd(), PollFlags::POLLIN),
        PollFd::new(reader.stop.as_fd(), PollFlags::POLLIN),
    ];
    match poll(&mut descriptors, PollTimeout::NONE) {
        Ok(_) => (),
        Err(Errno::EINTR) => return Ok(Ready::Idle),
        Err(source) => return Err(PollSnafu.into_error(source)),
    }
    let [input, stop] = descriptors.map(|descriptor| {
        descriptor.revents().unwrap_or(PollFlags::empty())
    });
    if !stop.is_empty() {
        return Ok(Ready::Stop);
    }
    if input.contains(PollFlags::POLLIN) {
        return Ok(Ready::Input);
    }
    ensure!(input.is_empty(), InputClosedSnafu);
    Ok(Ready::Idle)
}

async fn _write_input(
    mut receiver: mpsc::Receiver<Vec<u8>>,
    mut input: Input,
) -> Result<(), Error> {
    while let Some(buffer) = receiver.recv().await {
        input.write_all(&buffer).await.context(InputSnafu)?;
    }
    input.shutdown().await.context(InputSnafu)
}

async fn _show_output(mut output: Output) -> Result<(), Error> {
    let mut tty = tokio::io::stdout();
    while let Some(chunk) =
        output.try_next().await.context(OutputSnafu)?
    {
        tty.write_all(chunk.as_ref()).await.context(ShowSnafu)?;
        tty.flush().await.context(ShowSnafu)?;
    }
    Ok(())
}

async fn _resize<Fut>(
    operation: impl Fn(Size) -> Fut,
) -> Result<(), Error>
where
    Fut: Future<Output = Result<(), DockerError>>,
{
    let mut sizes =
        signal(SignalKind::window_change()).context(SignalSnafu)?;
    loop {
        let (width, height) = terminal::size().context(SizeSnafu)?;
        let resized = operation(Size::new(width, height)).await;
        // docker answers 404 or 409 while the shell starts or after it
        // exits, and neither of those needs a resize
        if !matches!(
            resized,
            Err(DockerResponseServerError {
                status_code: 404 | 409,
                ..
            })
        ) {
            resized.context(ResizeSnafu)?;
        }
        ensure!(sizes.recv().await.is_some(), SignalClosedSnafu);
    }
}
