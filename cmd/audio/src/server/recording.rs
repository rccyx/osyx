use super::{
    Error,
    error::{
        BufferSizeSnafu, CreatePlaybackSnafu, CreateTestSnafu,
        NothingRecordedSnafu, PlaySnafu, PlaybackFailedSnafu,
        PositionSnafu, ReadTestSnafu, ReleaseTestSnafu,
        StartTestSnafu, StillRecordingSnafu, TestDisconnectedSnafu,
        WritePlaybackSnafu,
    },
};
use crate::model::Recording;
use pulse::{
    context::Context,
    def::BufferAttr,
    operation::Operation,
    sample::{Format, Spec},
    stream::{FlagSet, PeekResult, SeekMode, State, Stream},
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{cell::Cell, rc::Rc};

pub(super) struct Request<'a> {
    pub context: &'a mut Context,
    pub device: Option<&'a str>,
}

type Drain = Operation<dyn FnMut(bool)>;

#[derive(Default)]
pub(super) struct Test {
    _capture: Option<Stream>,
    _playback: Option<Stream>,
    _drain: Option<Drain>,
    _finished: Rc<Cell<Option<bool>>>,
    _bytes: Vec<u8>,
    _position: usize,
    _peak: u16,
}

const SPEC: Spec = Spec {
    format: Format::S16le,
    channels: 1,
    rate: 48_000,
};

const BUFFER: BufferAttr = BufferAttr {
    maxlength: u32::MAX,
    tlength: 9_600,
    prebuf: u32::MAX,
    minreq: u32::MAX,
    fragsize: 4_800,
};

impl Test {
    pub fn record(
        &mut self,
        request: Request<'_>,
    ) -> Result<(), Error> {
        let Request { context, device } = request;
        self.clear();
        let mut stream =
            Stream::new(context, "Microphone test", &SPEC, None)
                .context(CreateTestSnafu)?;
        stream
            .connect_record(
                device,
                Some(&BUFFER),
                FlagSet::ADJUST_LATENCY,
            )
            .context(StartTestSnafu)?;
        self._capture = Some(stream);
        Ok(())
    }

    pub fn play(
        &mut self,
        context: &mut Context,
    ) -> Result<(), Error> {
        ensure!(self._capture.is_none(), StillRecordingSnafu);
        ensure!(!self._bytes.is_empty(), NothingRecordedSnafu);
        self.stop();
        let mut stream = Stream::new(
            context,
            "Microphone test playback",
            &SPEC,
            None,
        )
        .context(CreatePlaybackSnafu)?;
        stream
            .connect_playback(
                None,
                Some(&BUFFER),
                FlagSet::ADJUST_LATENCY,
                None,
                None,
            )
            .context(PlaySnafu)?;
        self._position = 0;
        self._finished.set(None);
        self._playback = Some(stream);
        Ok(())
    }

    pub fn poll(&mut self) -> Result<(), Error> {
        let result = self._read().and_then(|()| self._write());
        if result.is_err() {
            self.stop();
        }
        result
    }

    pub fn stop(&mut self) {
        if let Some(mut operation) = self._drain.take() {
            operation.cancel();
        }
        let streams = [self._capture.take(), self._playback.take()];
        for mut stream in streams.into_iter().flatten() {
            let _disconnected = stream.disconnect();
        }
        self._peak = 0;
    }

    pub fn clear(&mut self) {
        self.stop();
        self._bytes.clear();
        self._position = 0;
    }

    pub fn status(&self) -> Recording {
        let bytes =
            u32::try_from(self._bytes.len()).unwrap_or(u32::MAX);
        Recording {
            capturing: self._capture.is_some(),
            playing: self._playback.is_some(),
            seconds: f64::from(bytes) / 96_000.0,
            peak: self._peak,
        }
    }

    fn _read(&mut self) -> Result<(), Error> {
        let Some(stream) = &mut self._capture else {
            return Ok(());
        };
        if !_ready(stream)? {
            return Ok(());
        }
        self._peak = 0;
        while let Some(peak) = _store(
            &mut self._bytes,
            &stream.peek().context(ReadTestSnafu)?,
        ) {
            self._peak = self._peak.max(peak);
            stream.discard().context(ReleaseTestSnafu)?;
        }
        Ok(())
    }

    fn _write(&mut self) -> Result<(), Error> {
        if let Some(ok) = self._finished.take() {
            self.stop();
            ensure!(ok, PlaybackFailedSnafu);
        }
        let Some(stream) = &mut self._playback else {
            return Ok(());
        };
        if !_ready(stream)? || self._drain.is_some() {
            return Ok(());
        }
        let size = stream.writable_size().context(BufferSizeSnafu)?;
        let remaining = self
            ._bytes
            .get(self._position..)
            .context(PositionSnafu)?;
        let count = size.min(remaining.len()) & !1;
        if let Some(chunk) =
            remaining.get(..count).filter(|chunk| !chunk.is_empty())
        {
            stream
                .write_copy(chunk, 0, SeekMode::Relative)
                .context(WritePlaybackSnafu)?;
            self._position = self._position.saturating_add(count);
        }
        if self._position == self._bytes.len() {
            self._drain =
                Some(_drain(stream, Rc::clone(&self._finished)));
        }
        Ok(())
    }
}

fn _ready(stream: &Stream) -> Result<bool, Error> {
    let state = stream.get_state();
    ensure!(
        !matches!(state, State::Failed | State::Terminated),
        TestDisconnectedSnafu
    );
    Ok(state == State::Ready)
}

// keeps one peeked chunk and returns its peak, None once nothing's left
fn _store(
    bytes: &mut Vec<u8>,
    chunk: &PeekResult<'_>,
) -> Option<u16> {
    match *chunk {
        PeekResult::Empty => None,
        PeekResult::Hole(size) => {
            bytes.resize(bytes.len().saturating_add(size), 0);
            Some(0)
        }
        PeekResult::Data(data) => {
            bytes.extend_from_slice(data);
            Some(_peak(data))
        }
    }
}

fn _peak(data: &[u8]) -> u16 {
    data.chunks_exact(2)
        .map(|pair| {
            let mut bytes = [0; 2];
            bytes.copy_from_slice(pair);
            i16::from_le_bytes(bytes).unsigned_abs()
        })
        .max()
        .unwrap_or(0)
}

// the playback stops once the server has played every queued byte
fn _drain(
    stream: &mut Stream,
    finished: Rc<Cell<Option<bool>>>,
) -> Drain {
    stream.drain(Some(Box::new(move |ok| finished.set(Some(ok)))))
}
