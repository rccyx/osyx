use super::destination;
use std::{fs, os::unix::fs::symlink};

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn unsafe_object_keys_cannot_escape_download_directory() -> Outcome {
    let root = tempfile::tempdir()?;
    for key in [
        "../photo",
        "/photo",
        "a/../photo",
        "a//photo",
        ".",
        "a/./photo",
        "",
    ] {
        assert!(destination(root.path(), key).is_err(), "{key:?}");
    }
    Ok(())
}

#[test]
fn nested_object_key_maps_under_download_directory() -> Outcome {
    let root = tempfile::tempdir()?;
    assert_eq!(
        destination(root.path(), "photos/family.jpg")?,
        root.path().join("photos/family.jpg")
    );
    Ok(())
}

#[test]
fn downloads_reject_symlink_destinations() -> Outcome {
    let root = tempfile::tempdir()?;
    let outside = tempfile::tempdir()?;
    fs::write(outside.path().join("photo"), "original")?;
    symlink(outside.path(), root.path().join("photos"))?;
    assert!(destination(root.path(), "photos/photo").is_err());
    assert_eq!(
        fs::read_to_string(outside.path().join("photo"))?,
        "original"
    );
    Ok(())
}
