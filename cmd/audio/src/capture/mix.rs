use super::{
    CHANNELS, Error, RATE,
    error::{
        BufferSnafu, NoSourcesSnafu, SampleRangeSnafu,
        SourceCountSnafu, UnalignedGapSnafu, UnalignedSnafu,
    },
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{collections::VecDeque, time::Duration};

const FRAMES: usize = 1024;
const BLOCK: usize = FRAMES * CHANNELS;
const MAX_SAMPLES: usize = 192_000;
const SAMPLE_BYTES: usize = size_of::<i16>();
const FRAME_BYTES: usize = CHANNELS * SAMPLE_BYTES;

#[derive(Default)]
pub(super) struct Queue {
    _samples: VecDeque<i16>,
}

pub(super) struct Mixer {
    _queues: Vec<Queue>,
    _sources: i32,
    _frames: u128,
}

impl Mixer {
    pub fn new(sources: usize) -> Result<Self, Error> {
        ensure!(sources > 0, NoSourcesSnafu);
        Ok(Self {
            _queues: (0..sources).map(|_| Queue::default()).collect(),
            _sources: i32::try_from(sources)
                .context(SourceCountSnafu)?,
            _frames: 0,
        })
    }

    pub fn queues(&mut self) -> &mut [Queue] {
        &mut self._queues
    }

    pub fn reset(&mut self) {
        for queue in &mut self._queues {
            queue._samples.clear();
        }
        self._frames = 0;
    }

    pub fn read(
        &mut self,
        elapsed: Duration,
    ) -> Result<Option<Vec<i16>>, Error> {
        let pending = self._pending(elapsed);
        if pending < FRAMES as u128 {
            return Ok(None);
        }
        self._block(FRAMES).map(Some)
    }

    pub fn finish(
        &mut self,
        elapsed: Duration,
    ) -> Result<Option<Vec<i16>>, Error> {
        let pending = self._pending(elapsed);
        if pending == 0 {
            return Ok(None);
        }
        // capped at FRAMES first, so the conversion can't fail
        let frames = usize::try_from(pending.min(FRAMES as u128))
            .unwrap_or(FRAMES);
        self._block(frames).map(Some)
    }

    fn _pending(&self, elapsed: Duration) -> u128 {
        let target =
            elapsed.as_nanos().saturating_mul(u128::from(RATE))
                / 1_000_000_000;
        target.saturating_sub(self._frames)
    }

    fn _block(&mut self, frames: usize) -> Result<Vec<i16>, Error> {
        let count = frames.saturating_mul(CHANNELS);
        let mut mixed = Vec::with_capacity(BLOCK);
        for _ in 0..count {
            mixed.push(self._sample()?);
        }
        mixed.resize(BLOCK, 0);
        self._frames = self._frames.saturating_add(frames as u128);
        Ok(mixed)
    }

    // a stalled source mixes as silence so the others keep advancing
    fn _sample(&mut self) -> Result<i16, Error> {
        let sum =
            self._queues.iter_mut().fold(0_i32, |sum, queue| {
                let sample =
                    queue._samples.pop_front().unwrap_or_default();
                sum.saturating_add(i32::from(sample))
            });
        let sample =
            sum.checked_div(self._sources).context(NoSourcesSnafu)?;
        i16::try_from(sample).context(SampleRangeSnafu)
    }
}

impl Queue {
    pub fn pcm(&mut self, bytes: &[u8]) -> Result<(), Error> {
        ensure!(
            bytes.len().is_multiple_of(FRAME_BYTES),
            UnalignedSnafu
        );
        let samples = _samples(bytes.len());
        self._room(samples);
        let offset = bytes
            .len()
            .saturating_sub(samples.saturating_mul(SAMPLE_BYTES));
        let bytes = bytes.get(offset..).context(BufferSnafu)?;
        self._samples.extend(bytes.chunks_exact(SAMPLE_BYTES).map(
            |sample| {
                let mut value = [0; 2];
                value.copy_from_slice(sample);
                i16::from_le_bytes(value)
            },
        ));
        Ok(())
    }

    pub fn hole(&mut self, bytes: usize) -> Result<(), Error> {
        ensure!(bytes.is_multiple_of(FRAME_BYTES), UnalignedGapSnafu);
        let samples = _samples(bytes);
        self._room(samples);
        self._samples
            .resize(self._samples.len().saturating_add(samples), 0);
        Ok(())
    }

    fn _room(&mut self, incoming: usize) {
        let excess = self
            ._samples
            .len()
            .saturating_add(incoming)
            .saturating_sub(MAX_SAMPLES);
        // stale frames can't play late without shifting audio against video
        drop(self._samples.drain(..excess.min(self._samples.len())));
    }
}

// only the newest MAX_SAMPLES of one chunk can ever be kept
fn _samples(bytes: usize) -> usize {
    bytes
        .checked_div(SAMPLE_BYTES)
        .unwrap_or_default()
        .min(MAX_SAMPLES)
}

#[cfg(test)]
#[path = "../../tests/unit/capture_mix.rs"]
mod tests;
