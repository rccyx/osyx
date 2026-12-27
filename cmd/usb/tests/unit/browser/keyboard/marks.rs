use super::{_finish, _fixture, _keys, Outcome};
use ratatui::crossterm::event::KeyCode;
use std::fs;

#[test]
fn target_folder_creation_preserves_marks_and_removed_file_key_is_inert()
-> Outcome {
    let mut fixture = _fixture()?;
    fs::write(fixture.usb.path().join("a.txt"), b"marked")?;
    fs::write(fixture.usb.path().join("b.txt"), b"unmarked")?;
    fixture.state.refresh()?;
    _keys(
        &mut fixture.state,
        &[
            KeyCode::Char(' '),
            KeyCode::Down,
            KeyCode::Tab,
            KeyCode::Char('f'),
        ],
    )?;
    assert!(fixture.state.popup.is_none());
    _keys(
        &mut fixture.state,
        &[
            KeyCode::Char('n'),
            KeyCode::Char('x'),
            KeyCode::Enter,
            KeyCode::Enter,
            KeyCode::Char('m'),
            KeyCode::Enter,
            KeyCode::Enter,
        ],
    )?;
    _finish(&mut fixture.state)?;
    assert_eq!(
        fs::read(fixture.local.path().join("x/a.txt"))?,
        b"marked"
    );
    assert!(!fixture.usb.path().join("a.txt").exists());
    assert_eq!(
        fs::read(fixture.usb.path().join("b.txt"))?,
        b"unmarked"
    );
    assert!(fixture.state.marked.is_empty());
    Ok(())
}

#[test]
fn clearing_marks_restores_highlighted_entry_fallback() -> Outcome {
    let mut fixture = _fixture()?;
    fs::write(fixture.usb.path().join("usb.txt"), b"USB")?;
    fs::write(fixture.local.path().join("local.txt"), b"local")?;
    fixture.state.refresh()?;
    _keys(
        &mut fixture.state,
        &[
            KeyCode::Char(' '),
            KeyCode::Tab,
            KeyCode::Char('x'),
            KeyCode::Char('c'),
            KeyCode::Enter,
            KeyCode::Enter,
        ],
    )?;
    _finish(&mut fixture.state)?;
    assert_eq!(
        fs::read(fixture.usb.path().join("local.txt"))?,
        b"local"
    );
    assert_eq!(fs::read(fixture.usb.path().join("usb.txt"))?, b"USB");
    assert!(!fixture.local.path().join("usb.txt").exists());
    Ok(())
}

#[test]
fn deleting_ancestor_recovers_pane_to_existing_parent() -> Outcome {
    let mut fixture = _fixture()?;
    fs::create_dir_all(fixture.usb.path().join("folder/nested"))?;
    fs::write(
        fixture.usb.path().join("folder/nested/file"),
        b"file",
    )?;
    fixture.state.refresh()?;
    _keys(
        &mut fixture.state,
        &[
            KeyCode::Char(' '),
            KeyCode::Enter,
            KeyCode::Enter,
            KeyCode::Char('d'),
            KeyCode::Enter,
        ],
    )?;
    _finish(&mut fixture.state)?;
    assert_eq!(fixture.state.pane()?.path(), fixture.usb.path());
    assert!(!fixture.usb.path().join("folder").exists());
    Ok(())
}
