use super::*;
use crate::geometry::Size;

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn capture_failure_preserves_readable_mp4() -> Outcome {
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
    media.video(Frame {
        pixels: &frame,
        pts: 0,
    })?;
    media.audio(&[0; 2048])?;
    let session = Session {
        media,
        frame,
        audio: None,
        clock: Instant::now(),
        last_pts: 0,
    };
    let recording = session._finish(Some(Error::AudioStopped))?;
    assert_eq!(recording.path, path);
    assert!(matches!(
        recording.interrupted,
        Some(Error::AudioStopped)
    ));
    let input = ffmpeg_next::format::input(&path)?;
    let medium = |kind| {
        input
            .streams()
            .any(|stream| stream.parameters().medium() == kind)
    };
    assert!(medium(ffmpeg_next::media::Type::Video));
    assert!(medium(ffmpeg_next::media::Type::Audio));
    Ok(())
}
