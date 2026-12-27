use super::{_load, Error};
use std::{fs, path::Path};

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn missing_config_records_into_home_recordings() -> Outcome {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("config.toml");
    let home = Path::new("/home/ünïcode user");
    assert_eq!(_load(&path, home)?, home.join("recordings"));
    Ok(())
}

#[test]
fn tilde_directory_resolves_under_home() -> Outcome {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("config.toml");
    let home = Path::new("/home/ünïcode user");
    fs::write(&path, "output_dir = '~//Videos/screen casts'")?;
    assert_eq!(_load(&path, home)?, home.join("Videos/screen casts"));
    Ok(())
}

#[test]
fn relative_directory_is_rejected_with_its_value() -> Outcome {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("config.toml");
    fs::write(&path, "output_dir = 'clips/2026'")?;
    let loaded = _load(&path, Path::new("/home/user"));
    assert!(matches!(
        loaded,
        Err(Error::Relative { value }) if value == "clips/2026"
    ));
    Ok(())
}
