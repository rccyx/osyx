use super::error::{
    AudioBehindSnafu, AudioClosedSnafu, AudioReadySnafu,
    AudioStartSnafu, AudioStoppedSnafu, Error, PanickedSnafu,
};
use crate::media::Media;
use audio::capture::{Capture, Options};
use snafu::{OptionExt, ResultExt};
use std::{
    sync::mpsc::{
        self, Receiver, RecvTimeoutError, Sender, SyncSender,
        TryRecvError, TrySendError,
    },
    thread::{self, Scope, ScopedJoinHandle},
    time::{Duration, Instant},
};

pub(super) struct Sound<'scope> {
    pub started: Instant,
    _blocks: Receiver<Vec<i16>>,
    _stop: Sender<Instant>,
    _worker: Option<ScopedJoinHandle<'scope, Result<(), Error>>>,
}

pub(super) struct Close<'a> {
    pub media: &'a mut Media,
    pub end: Instant,
}

struct Producer {
    options: Options,
    ready: SyncSender<Instant>,
    blocks: SyncSender<Vec<i16>>,
    stop: Receiver<Instant>,
}

struct Pipe<'a> {
    capture: &'a mut Capture,
    blocks: &'a SyncSender<Vec<i16>>,
}

#[derive(Clone, Copy)]
struct Span {
    started: Instant,
    end: Instant,
}

const POLL: Duration = Duration::from_millis(4);
// samples this recent may still be missing a source, so they wait
const JITTER: Duration = Duration::from_millis(100);
const BACKLOG: usize = 1024;

impl<'scope> Sound<'scope> {
    pub fn start<'env>(
        scope: &'scope Scope<'scope, 'env>,
        options: Options,
    ) -> Result<Self, Error> {
        let (ready, startup) = mpsc::sync_channel(1);
        let (blocks, rx) = mpsc::sync_channel(BACKLOG);
        let (stop, end) = mpsc::channel();
        let worker = scope.spawn(move || {
            _run(Producer {
                options,
                ready,
                blocks,
                stop: end,
            })
        });
        let mut sound = Self {
            started: Instant::now(),
            _blocks: rx,
            _stop: stop,
            _worker: Some(worker),
        };
        // a closed startup channel means the worker gave up, and its
        // join carries the reason
        let Ok(started) = startup.recv() else {
            sound._join()?;
            return AudioStartSnafu.fail();
        };
        sound.started = started;
        Ok(sound)
    }

    pub fn drain(&mut self, media: &mut Media) -> Result<(), Error> {
        loop {
            match self._blocks.try_recv() {
                Ok(samples) => media.audio(&samples)?,
                Err(TryRecvError::Empty) => return Ok(()),
                Err(TryRecvError::Disconnected) => break,
            }
        }
        self._lost()
    }

    pub fn finish(mut self, close: Close<'_>) -> Result<(), Error> {
        let Close { media, end } = close;
        // a worker that already exited has nothing left to flush, and
        // its error comes out of the join below
        let _sent = self._stop.send(end);
        let encoded = self
            ._blocks
            .iter()
            .try_for_each(|samples| media.audio(&samples));
        let captured = self._join();
        encoded?;
        captured
    }

    fn _lost(&mut self) -> Result<(), Error> {
        self._join()?;
        AudioStoppedSnafu.fail()
    }

    // the panic hook already wrote the message to the worker log
    fn _join(&mut self) -> Result<(), Error> {
        let Some(worker) = self._worker.take() else {
            return Ok(());
        };
        worker
            .join()
            .ok()
            .context(PanickedSnafu { thread: "audio" })?
    }
}

impl Pipe<'_> {
    fn _forward(&mut self, until: Duration) -> Result<(), Error> {
        self.capture.poll()?;
        while let Some(samples) = self.capture.read(until)? {
            _send(self.blocks, samples)?;
        }
        Ok(())
    }

    // late packets still land while the jitter window drains
    fn _close(&mut self, span: Span) -> Result<(), Error> {
        let Span { started, end } = span;
        while end.elapsed() < JITTER {
            self.capture.poll()?;
            thread::sleep(POLL);
        }
        self.capture.poll()?;
        let elapsed = end.saturating_duration_since(started);
        while let Some(samples) = self.capture.finish(elapsed)? {
            _send(self.blocks, samples)?;
        }
        Ok(())
    }
}

fn _run(producer: Producer) -> Result<(), Error> {
    let Producer {
        options,
        ready,
        blocks,
        stop,
    } = producer;
    let mut capture = Capture::open(options)?;
    let started = capture.start()?;
    ready.send(started).context(AudioReadySnafu)?;
    let mut pipe = Pipe {
        capture: &mut capture,
        blocks: &blocks,
    };
    loop {
        pipe._forward(started.elapsed().saturating_sub(JITTER))?;
        match stop.recv_timeout(POLL) {
            Ok(end) => return pipe._close(Span { started, end }),
            Err(RecvTimeoutError::Timeout) => (),
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

fn _send(
    blocks: &SyncSender<Vec<i16>>,
    samples: Vec<i16>,
) -> Result<(), Error> {
    match blocks.try_send(samples) {
        Ok(()) => Ok(()),
        Err(TrySendError::Full(_)) => AudioBehindSnafu.fail(),
        Err(TrySendError::Disconnected(_)) => AudioClosedSnafu.fail(),
    }
}
