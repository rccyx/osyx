use super::{RenameTo, create_folder, plan_rename, rename};
use std::{error::Error, ffi::OsStr, fs, fs::File};

type Outcome = Result<(), Box<dyn Error>>;

#[test]
fn creates_folder_without_replacing_existing_entries() -> Outcome {
    let root = tempfile::tempdir()?;
    let dir = File::open(root.path())?;
    create_folder(&dir, OsStr::new("folder"))?;
    fs::write(root.path().join("note.txt"), b"keep")?;
    assert!(create_folder(&dir, OsStr::new("folder")).is_err());
    assert!(create_folder(&dir, OsStr::new("note.txt")).is_err());
    assert!(root.path().join("folder").is_dir());
    assert_eq!(fs::read(root.path().join("note.txt"))?, b"keep");
    Ok(())
}

#[test]
fn rejects_names_outside_current_directory() -> Outcome {
    let root = tempfile::tempdir()?;
    let dir = File::open(root.path())?;
    for name in [
        "",
        ".",
        "..",
        "../escape",
        "nested/name",
        "/tmp/escape",
        "bad\0name",
    ] {
        assert!(create_folder(&dir, OsStr::new(name)).is_err());
    }
    assert_eq!(fs::read_dir(root.path())?.count(), 0);
    Ok(())
}

#[test]
fn renames_without_overwriting_destination() -> Outcome {
    let root = tempfile::tempdir()?;
    let dir = File::open(root.path())?;
    fs::write(root.path().join("a"), b"source")?;
    fs::write(root.path().join("b"), b"existing")?;
    let source = plan_rename(&dir, "a".into())?;
    let collision = rename(
        &dir,
        RenameTo {
            source: &source,
            name: OsStr::new("b"),
        },
    );
    assert!(collision.is_err());
    rename(
        &dir,
        RenameTo {
            source: &source,
            name: OsStr::new("c"),
        },
    )?;
    assert_eq!(fs::read(root.path().join("b"))?, b"existing");
    assert_eq!(fs::read(root.path().join("c"))?, b"source");
    assert!(!root.path().join("a").exists());
    Ok(())
}

#[test]
fn refuses_renaming_a_replaced_entry() -> Outcome {
    let root = tempfile::tempdir()?;
    let dir = File::open(root.path())?;
    fs::write(root.path().join("a"), b"source")?;
    let source = plan_rename(&dir, "a".into())?;
    fs::rename(root.path().join("a"), root.path().join("original"))?;
    fs::write(root.path().join("a"), b"new")?;
    let renamed = rename(
        &dir,
        RenameTo {
            source: &source,
            name: OsStr::new("c"),
        },
    );
    assert!(renamed.is_err());
    assert_eq!(fs::read(root.path().join("a"))?, b"new");
    Ok(())
}
