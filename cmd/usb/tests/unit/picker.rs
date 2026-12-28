use super::{Kind, Picker};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::{error::Error, fs, path::PathBuf};
use tempfile::TempDir;

type Outcome = Result<(), Box<dyn Error>>;

fn _home() -> Result<TempDir, Box<dyn Error>> {
    let home = tempfile::tempdir()?;
    fs::create_dir_all(home.path().join("isos/old"))?;
    fs::create_dir(home.path().join("Music"))?;
    fs::create_dir(home.path().join(".cache"))?;
    fs::write(home.path().join("isos/osyx.iso"), "osyx")?;
    fs::write(home.path().join("isos/debian.ISO"), "debian")?;
    fs::write(home.path().join("isos/notes.txt"), "notes")?;
    fs::write(home.path().join("isos/drive.bin"), "drive")?;
    Ok(home)
}

fn _press(picker: &mut Picker, code: KeyCode) -> Option<PathBuf> {
    picker.key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn _write(picker: &mut Picker, text: &str) {
    for ch in text.chars() {
        _press(picker, KeyCode::Char(ch));
    }
}

fn _names(picker: &Picker) -> Vec<&str> {
    picker
        .entries
        .iter()
        .map(|entry| entry.name.as_str())
        .collect()
}

#[test]
fn an_image_is_found_without_typing() -> Outcome {
    let home = _home()?;
    let mut picker = Picker::open(home.path().into());
    assert_eq!(_names(&picker), ["isos", "Music"]);
    assert!(_press(&mut picker, KeyCode::Enter).is_none());
    assert_eq!(picker.input.value(), "~/isos/");
    assert_eq!(_names(&picker), ["debian.ISO", "osyx.iso", "old"]);
    _press(&mut picker, KeyCode::Down);
    assert_eq!(
        _press(&mut picker, KeyCode::Enter),
        Some(home.path().join("isos/osyx.iso"))
    );
    Ok(())
}

#[test]
fn typing_narrows_and_tab_completes() -> Outcome {
    let home = _home()?;
    let mut picker = Picker::open(home.path().into());
    _write(&mut picker, "IS");
    _press(&mut picker, KeyCode::Tab);
    _write(&mut picker, "os");
    assert_eq!(_names(&picker), ["osyx.iso"]);
    assert!(
        picker
            .entries
            .iter()
            .all(|entry| matches!(entry.kind, Kind::Image(4)))
    );
    _press(&mut picker, KeyCode::Tab);
    assert_eq!(picker.input.value(), "~/isos/osyx.iso");
    Ok(())
}

#[test]
fn a_file_with_another_ending_works_when_typed() -> Outcome {
    let home = _home()?;
    let mut picker = Picker::open(home.path().into());
    _write(&mut picker, "isos/drive.bin");
    assert_eq!(
        _press(&mut picker, KeyCode::Enter),
        Some(home.path().join("isos/drive.bin"))
    );
    Ok(())
}

#[test]
fn a_wrong_path_says_so_and_stays() -> Outcome {
    let home = _home()?;
    let mut picker = Picker::open(home.path().into());
    _write(&mut picker, "isos/nope.iso");
    assert!(_press(&mut picker, KeyCode::Enter).is_none());
    assert_eq!(picker.input.value(), "~/isos/nope.iso");
    assert_eq!(picker.error, "There's no image at ~/isos/nope.iso");
    Ok(())
}

#[test]
fn a_backup_keeps_its_name_in_another_folder() -> Outcome {
    let home = _home()?;
    let mut picker = Picker::save(home.path().into(), "sandisk.img");
    assert_eq!(_names(&picker), ["isos", "Music"]);
    _press(&mut picker, KeyCode::Tab);
    assert_eq!(picker.input.value(), "~/isos/sandisk.img");
    assert_eq!(
        _press(&mut picker, KeyCode::Enter),
        Some(home.path().join("isos/sandisk.img"))
    );
    Ok(())
}

#[test]
fn a_backup_never_replaces_a_file() -> Outcome {
    let home = _home()?;
    let mut picker =
        Picker::save(home.path().into(), "isos/osyx.iso");
    assert!(_press(&mut picker, KeyCode::Enter).is_none());
    assert_eq!(picker.error, "~/isos/osyx.iso already exists");
    Ok(())
}
