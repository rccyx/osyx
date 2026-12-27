use super::{
    Control, Error, Phase, Progress,
    error::{
        CanceledSnafu, ChunkSnafu, LengthSnafu, MismatchSnafu,
        ReadSnafu, ReadSourceSnafu, ReadTargetSnafu,
        VerifyCanceledSnafu, WriteSnafu,
    },
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    fs::File,
    io::{Read, Write},
    sync::atomic::Ordering,
    time::Instant,
};

pub struct Stream<'a> {
    pub source: &'a mut File,
    pub target: &'a mut File,
    pub size: u64,
    pub phase: Phase,
}

#[derive(Clone, Copy)]
struct Sample {
    done: u64,
    total: u64,
    start: Instant,
}

const CHUNK: usize = 1024 * 1024;

pub fn copy(
    stream: &mut Stream<'_>,
    control: &mut Control<'_>,
) -> Result<(), Error> {
    let mut buffer = vec![0; CHUNK];
    let start = Instant::now();
    let mut done = 0_u64;
    while done < stream.size {
        ensure!(
            !control.cancel.load(Ordering::Relaxed),
            CanceledSnafu
        );
        let count = _count(stream.size.saturating_sub(done))?;
        let chunk =
            buffer.get_mut(..count).context(ChunkSnafu { count })?;
        stream.source.read_exact(chunk).context(ReadSnafu)?;
        stream.target.write_all(chunk).context(WriteSnafu)?;
        done = done.saturating_add(
            u64::try_from(count).context(LengthSnafu)?,
        );
        (control.report)(_progress(
            stream.phase,
            Sample {
                done,
                total: stream.size,
                start,
            },
        ));
    }
    Ok(())
}

pub fn verify(
    stream: &mut Stream<'_>,
    control: &mut Control<'_>,
) -> Result<(), Error> {
    let mut source = vec![0; CHUNK];
    let mut target = vec![0; CHUNK];
    let start = Instant::now();
    let mut done = 0_u64;
    while done < stream.size {
        ensure!(
            !control.cancel.load(Ordering::Relaxed),
            VerifyCanceledSnafu
        );
        let count = _count(stream.size.saturating_sub(done))?;
        let expected =
            source.get_mut(..count).context(ChunkSnafu { count })?;
        let actual =
            target.get_mut(..count).context(ChunkSnafu { count })?;
        stream
            .source
            .read_exact(expected)
            .context(ReadSourceSnafu)?;
        stream.target.read_exact(actual).context(ReadTargetSnafu)?;
        ensure!(expected == actual, MismatchSnafu { offset: done });
        done = done.saturating_add(
            u64::try_from(count).context(LengthSnafu)?,
        );
        (control.report)(_progress(
            stream.phase,
            Sample {
                done,
                total: stream.size,
                start,
            },
        ));
    }
    Ok(())
}

fn _progress(phase: Phase, sample: Sample) -> Progress {
    let rate = u128::from(sample.done)
        .saturating_mul(1_000_000_000)
        .checked_div(sample.start.elapsed().as_nanos())
        .and_then(|rate| u64::try_from(rate).ok())
        .unwrap_or_default();
    Progress {
        phase,
        done: sample.done,
        total: sample.total,
        rate,
    }
}

fn _count(remaining: u64) -> Result<usize, Error> {
    let chunk = u64::try_from(CHUNK).context(LengthSnafu)?;
    usize::try_from(remaining.min(chunk)).context(LengthSnafu)
}

#[cfg(test)]
#[path = "../../tests/unit/image.rs"]
mod tests;
