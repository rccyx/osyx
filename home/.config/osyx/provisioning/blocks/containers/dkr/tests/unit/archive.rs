use super::*;
use std::io::Cursor;

type Outcome = Result<(), Box<dyn std::error::Error>>;

fn archive(
    name: &str,
    contents: &[u8],
) -> Result<NamedTempFile, Box<dyn std::error::Error>> {
    let archive = NamedTempFile::new()?;
    let mut tar = tar::Builder::new(archive.reopen()?);
    let mut header = tar::Header::new_gnu();
    header.set_size(u64::try_from(contents.len())?);
    header.set_mode(0o644);
    header.set_cksum();
    tar.append_data(&mut header, name, Cursor::new(contents))?;
    tar.finish()?;
    Ok(archive)
}

#[test]
fn copy_keeps_an_existing_destination() -> Outcome {
    let destination = tempfile::tempdir()?;
    let existing = destination.path().join("settings");
    fs::write(&existing, b"local")?;
    let archive = archive("settings", b"container")?;
    let published = _publish(&archive, destination.path());
    assert!(matches!(published, Err(Error::Publish { .. })));
    assert_eq!(fs::read(existing)?, b"local");
    assert_eq!(fs::read_dir(destination.path())?.count(), 1);
    Ok(())
}

#[test]
fn copy_publishes_into_the_destination() -> Outcome {
    let destination = tempfile::tempdir()?;
    let archive = archive("settings", b"container")?;
    let published = _publish(&archive, destination.path())?;
    assert_eq!(published, destination.path().join("settings"));
    assert_eq!(fs::read(published)?, b"container");
    Ok(())
}
