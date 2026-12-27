use super::{_load, _save, DynamicImage, Source};
use std::error::Error;

type Outcome = Result<(), Box<dyn Error>>;

#[test]
fn stale_thumbnail_is_rejected_after_source_changes() -> Outcome {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("wallpaper.png");
    std::fs::write(&path, b"source")?;
    let mut source = Source::_read(&path)?;
    source.cache = directory.path().join("thumbnail.png");
    _save(&source, &DynamicImage::new_rgba8(64, 36))?;
    let loaded =
        _load(&source).ok_or("fresh thumbnail wasn't reused")?;
    assert_eq!((loaded.width(), loaded.height()), (64, 36));
    source.mtime = "0".into();
    assert!(_load(&source).is_none());
    Ok(())
}
