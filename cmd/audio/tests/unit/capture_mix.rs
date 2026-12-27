use super::*;
use std::error::Error;

type Outcome = Result<(), Box<dyn Error>>;

fn _elapsed(frames: usize) -> Duration {
    let nanos = (frames as u128)
        .saturating_mul(1_000_000_000)
        .div_ceil(u128::from(RATE));
    Duration::from_nanos(u64::try_from(nanos).unwrap_or(u64::MAX))
}

fn _pcm(sample: i16, frames: usize) -> Vec<u8> {
    sample.to_le_bytes().repeat(frames.saturating_mul(CHANNELS))
}

#[test]
fn microphone_continues_for_minutes_while_desktop_is_silent()
-> Outcome {
    let mut mixer = Mixer::new(2)?;
    for block in 1_usize..=6000 {
        mixer
            .queues()
            .first_mut()
            .ok_or("microphone missing")?
            .pcm(&_pcm(8000, FRAMES))?;
        let output = mixer
            .read(_elapsed(block.saturating_mul(FRAMES)))?
            .ok_or("audio block missing")?;
        assert_eq!(output, vec![4000; BLOCK]);
    }
    assert!(
        mixer.queues().iter().all(|queue| queue._samples.is_empty())
    );
    Ok(())
}

#[test]
fn desktop_continues_when_microphone_delivers_no_samples() -> Outcome
{
    let mut mixer = Mixer::new(2)?;
    mixer
        .queues()
        .last_mut()
        .ok_or("desktop missing")?
        .pcm(&_pcm(4000, FRAMES))?;
    let output =
        mixer.read(_elapsed(FRAMES))?.ok_or("audio block missing")?;
    assert_eq!(output, vec![2000; BLOCK]);
    Ok(())
}

#[test]
fn unequal_source_chunks_are_mixed_on_one_clock() -> Outcome {
    let mut mixer = Mixer::new(2)?;
    mixer
        .queues()
        .first_mut()
        .ok_or("microphone missing")?
        .pcm(&_pcm(8000, FRAMES))?;
    mixer
        .queues()
        .last_mut()
        .ok_or("desktop missing")?
        .pcm(&_pcm(4000, FRAMES / 2))?;
    let output =
        mixer.read(_elapsed(FRAMES))?.ok_or("audio block missing")?;
    assert!(
        output.iter().take(BLOCK / 2).all(|sample| *sample == 6000)
    );
    assert!(
        output.iter().skip(BLOCK / 2).all(|sample| *sample == 4000)
    );
    assert!(mixer.read(_elapsed(FRAMES))?.is_none());
    Ok(())
}

#[test]
fn single_source_preserves_amplitude_and_stereo() -> Outcome {
    let mut mixer = Mixer::new(1)?;
    let stereo =
        [12_000_i16.to_le_bytes(), (-7_000_i16).to_le_bytes()]
            .concat()
            .repeat(FRAMES);
    mixer
        .queues()
        .first_mut()
        .ok_or("source missing")?
        .pcm(&stereo)?;
    let output =
        mixer.read(_elapsed(FRAMES))?.ok_or("audio block missing")?;
    assert!(
        output
            .chunks_exact(CHANNELS)
            .all(|frame| frame == [12000, -7000])
    );
    Ok(())
}

#[test]
fn final_partial_block_is_padded_without_consuming_later_samples()
-> Outcome {
    let mut mixer = Mixer::new(1)?;
    mixer
        .queues()
        .first_mut()
        .ok_or("source missing")?
        .pcm(&_pcm(1234, FRAMES))?;
    let elapsed = _elapsed(FRAMES / 2);
    assert!(mixer.read(elapsed)?.is_none());
    let output =
        mixer.finish(elapsed)?.ok_or("audio tail missing")?;
    assert!(
        output.iter().take(BLOCK / 2).all(|sample| *sample == 1234)
    );
    assert!(output.iter().skip(BLOCK / 2).all(|sample| *sample == 0));
    assert!(mixer.finish(elapsed)?.is_none());
    Ok(())
}

#[test]
fn large_input_chunk_retains_bounded_recent_pcm() -> Outcome {
    let mut queue = Queue::default();
    queue.pcm(&_pcm(100, MAX_SAMPLES / CHANNELS))?;
    queue.pcm(&_pcm(200, MAX_SAMPLES))?;
    assert_eq!(queue._samples.len(), MAX_SAMPLES);
    assert!(queue._samples.iter().all(|sample| *sample == 200));
    Ok(())
}

#[test]
fn holes_preserve_stereo_silence_without_growing_unbounded() -> Outcome
{
    let mut queue = Queue::default();
    queue.hole(MAX_SAMPLES.saturating_mul(FRAME_BYTES))?;
    assert_eq!(queue._samples.len(), MAX_SAMPLES);
    assert!(queue._samples.iter().all(|sample| *sample == 0));
    Ok(())
}
