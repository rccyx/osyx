use super::*;

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn writes_readable_mp4_with_audio() -> Outcome {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("recording 2026-12-12.mp4");
    let frame = Pixels {
        size: Size {
            width: 64,
            height: 64,
        },
        bytes: vec![128; 64 * 64 * 4],
        rgba: false,
    };
    let mut media = Media::open(Options {
        path: &path,
        size: frame.size,
        height: None,
        audio: true,
    })?;
    for tick in 0_i64..12 {
        media.video(Frame {
            pixels: &frame,
            pts: tick.saturating_mul(22),
        })?;
        media.audio(&[0; 2048])?;
    }
    assert_eq!(media.finish()?, path);
    let input = ff::format::input(&path)?;
    let mediums: Vec<_> = input
        .streams()
        .map(|stream| stream.parameters().medium())
        .collect();
    assert!(mediums.contains(&ff::media::Type::Video));
    assert!(mediums.contains(&ff::media::Type::Audio));
    Ok(())
}

#[test]
fn rejects_frames_after_a_resize() -> Outcome {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("recording.mp4");
    let mut media = Media::open(Options {
        path: &path,
        size: Size {
            width: 64,
            height: 64,
        },
        height: None,
        audio: false,
    })?;
    let resized = Pixels {
        size: Size {
            width: 32,
            height: 64,
        },
        bytes: vec![0; 32 * 64 * 4],
        rgba: true,
    };
    let encoded = media.video(Frame {
        pixels: &resized,
        pts: 0,
    });
    assert!(matches!(encoded, Err(Error::Resized)));
    Ok(())
}
