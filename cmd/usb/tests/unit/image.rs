use super::{CHUNK, Control, Phase, Stream, copy, verify};
use std::{
    error::Error,
    io::{Read, Seek, Write},
    sync::atomic::AtomicBool,
};

type Outcome = Result<(), Box<dyn Error>>;

#[test]
fn copies_and_verifies_image_that_ends_mid_chunk() -> Outcome {
    let mut source = tempfile::tempfile()?;
    let mut target = tempfile::tempfile()?;
    let bytes = vec![42; CHUNK.saturating_add(37)];
    source.write_all(&bytes)?;
    source.rewind()?;
    let cancel = AtomicBool::new(false);
    let mut report = |_| {};
    let mut control = Control {
        cancel: &cancel,
        report: &mut report,
    };
    let size = u64::try_from(bytes.len())?;
    copy(
        &mut Stream {
            source: &mut source,
            target: &mut target,
            size,
            phase: Phase::Writing,
        },
        &mut control,
    )?;
    source.rewind()?;
    target.rewind()?;
    verify(
        &mut Stream {
            source: &mut source,
            target: &mut target,
            size,
            phase: Phase::Verifying,
        },
        &mut control,
    )?;
    target.rewind()?;
    let mut actual = Vec::new();
    target.read_to_end(&mut actual)?;
    assert_eq!(actual, bytes);
    Ok(())
}

#[test]
fn cancellation_does_not_write_first_chunk() -> Outcome {
    let mut source = tempfile::tempfile()?;
    let mut target = tempfile::tempfile()?;
    source.write_all(b"image")?;
    source.rewind()?;
    let cancel = AtomicBool::new(true);
    let mut report = |_| {};
    let copied = copy(
        &mut Stream {
            source: &mut source,
            target: &mut target,
            size: 5,
            phase: Phase::Writing,
        },
        &mut Control {
            cancel: &cancel,
            report: &mut report,
        },
    );
    assert!(copied.is_err());
    assert_eq!(target.metadata()?.len(), 0);
    Ok(())
}

#[test]
fn verification_detects_mismatch() -> Outcome {
    let mut source = tempfile::tempfile()?;
    let mut target = tempfile::tempfile()?;
    source.write_all(b"image")?;
    target.write_all(b"wrong")?;
    source.rewind()?;
    target.rewind()?;
    let cancel = AtomicBool::new(false);
    let mut report = |_| {};
    let verified = verify(
        &mut Stream {
            source: &mut source,
            target: &mut target,
            size: 5,
            phase: Phase::Verifying,
        },
        &mut Control {
            cancel: &cancel,
            report: &mut report,
        },
    );
    let Err(error) = verified else {
        return Err("mismatch was not detected".into());
    };
    assert!(error.to_string().contains("verification mismatch"));
    Ok(())
}
