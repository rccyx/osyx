use super::{_finish, _fixture, _key, _keys, _render, Outcome};
use ratatui::crossterm::event::KeyCode;
use std::fs;

#[test]
fn copies_marked_usb_files_after_switching_and_navigating_local_pane()
-> Outcome {
    let mut fixture = _fixture()?;
    let destination = fixture.local.path().join("destination");
    fs::create_dir(&destination)?;
    fs::write(fixture.usb.path().join("a.txt"), b"USB a")?;
    fs::write(fixture.usb.path().join("b.txt"), b"USB b")?;
    fs::write(fixture.usb.path().join("unmarked.txt"), b"unmarked")?;
    fs::write(destination.join("unmarked.txt"), b"local")?;
    fixture.state.refresh()?;
    _keys(
        &mut fixture.state,
        &[
            KeyCode::Char(' '),
            KeyCode::Down,
            KeyCode::Char(' '),
            KeyCode::Down,
            KeyCode::Tab,
            KeyCode::Enter,
            KeyCode::Down,
        ],
    )?;
    let rendered = _render(&mut fixture.state)?;
    assert!(rendered.contains("2 marked"));
    assert!(rendered.contains("[✓] a.txt"));
    assert!(rendered.contains("[✓] b.txt"));
    assert!(!rendered.contains("[✓] unmarked.txt"));
    _key(&mut fixture.state, KeyCode::Char('c'))?;
    let rendered = _render(&mut fixture.state)?;
    assert!(rendered.contains("Copy to"));
    assert!(
        rendered
            .contains(&format!("Local · {}", destination.display()))
    );
    _key(&mut fixture.state, KeyCode::Enter)?;
    let rendered = _render(&mut fixture.state)?;
    assert!(
        rendered.contains(&format!("To: {}", destination.display()))
    );
    assert!(rendered.contains(
        &fixture.usb.path().join("a.txt").display().to_string()
    ));
    assert!(!destination.join("a.txt").exists());
    _key(&mut fixture.state, KeyCode::Esc)?;
    assert_eq!(fixture.state.marked_count(), 2);
    _keys(
        &mut fixture.state,
        &[KeyCode::Char('c'), KeyCode::Enter, KeyCode::Enter],
    )?;
    _finish(&mut fixture.state)?;
    assert_eq!(fs::read(destination.join("a.txt"))?, b"USB a");
    assert_eq!(fs::read(destination.join("b.txt"))?, b"USB b");
    assert_eq!(fs::read(destination.join("unmarked.txt"))?, b"local");
    assert!(fixture.usb.path().join("a.txt").exists());
    assert!(fixture.state.marked.is_empty());
    Ok(())
}

#[test]
fn moves_local_marks_to_usb_after_switching_panes() -> Outcome {
    let mut fixture = _fixture()?;
    fs::write(fixture.local.path().join("local.txt"), b"local")?;
    fs::write(fixture.usb.path().join("untouched.txt"), b"USB")?;
    fixture.state.refresh()?;
    _keys(
        &mut fixture.state,
        &[
            KeyCode::Tab,
            KeyCode::Char(' '),
            KeyCode::Tab,
            KeyCode::Char('m'),
            KeyCode::Enter,
            KeyCode::Enter,
        ],
    )?;
    _finish(&mut fixture.state)?;
    assert_eq!(
        fs::read(fixture.usb.path().join("local.txt"))?,
        b"local"
    );
    assert_eq!(
        fs::read(fixture.usb.path().join("untouched.txt"))?,
        b"USB"
    );
    assert!(!fixture.local.path().join("local.txt").exists());
    assert!(fixture.state.marked.is_empty());
    Ok(())
}

#[test]
fn marks_from_both_panes_and_multiple_folders_copy_to_chosen_destination()
-> Outcome {
    let mut fixture = _fixture()?;
    let child = fixture.usb.path().join("folder");
    fs::create_dir(&child)?;
    fs::write(child.join("child.txt"), b"child")?;
    fs::write(fixture.usb.path().join("root.txt"), b"root")?;
    fs::write(fixture.local.path().join("local.txt"), b"local")?;
    fixture.state.refresh()?;
    _keys(
        &mut fixture.state,
        &[
            KeyCode::Down,
            KeyCode::Char(' '),
            KeyCode::Up,
            KeyCode::Enter,
            KeyCode::Char(' '),
            KeyCode::Tab,
            KeyCode::Char(' '),
        ],
    )?;
    assert_eq!(fixture.state.marked_count(), 3);
    let rendered = _render(&mut fixture.state)?;
    assert!(rendered.contains("[✓] child.txt"));
    assert!(rendered.contains("[✓] local.txt"));
    _keys(&mut fixture.state, &[KeyCode::Char('c'), KeyCode::Enter])?;
    let rendered = _render(&mut fixture.state)?;
    assert!(rendered.contains("Already there"));
    _key(&mut fixture.state, KeyCode::Enter)?;
    _finish(&mut fixture.state)?;
    assert_eq!(
        fs::read(fixture.local.path().join("root.txt"))?,
        b"root"
    );
    assert_eq!(
        fs::read(fixture.local.path().join("child.txt"))?,
        b"child"
    );
    assert_eq!(
        fs::read(fixture.local.path().join("local.txt"))?,
        b"local"
    );
    assert_eq!(fs::read(child.join("child.txt"))?, b"child");
    Ok(())
}

#[test]
fn chooses_a_different_folder_in_the_same_pane() -> Outcome {
    let mut fixture = _fixture()?;
    fs::create_dir(fixture.usb.path().join("a"))?;
    fs::create_dir(fixture.usb.path().join("b"))?;
    fs::write(fixture.usb.path().join("a/item.txt"), b"item")?;
    fixture.state.refresh()?;
    _keys(
        &mut fixture.state,
        &[
            KeyCode::Enter,
            KeyCode::Char(' '),
            KeyCode::Left,
            KeyCode::Down,
            KeyCode::Enter,
            KeyCode::Char('m'),
            KeyCode::Down,
            KeyCode::Enter,
            KeyCode::Enter,
        ],
    )?;
    _finish(&mut fixture.state)?;
    assert_eq!(
        fs::read(fixture.usb.path().join("b/item.txt"))?,
        b"item"
    );
    assert!(!fixture.usb.path().join("a/item.txt").exists());
    assert!(!fixture.local.path().join("item.txt").exists());
    Ok(())
}

#[test]
fn duplicate_destination_names_require_explicit_skip() -> Outcome {
    let mut fixture = _fixture()?;
    let child = fixture.usb.path().join("folder");
    fs::create_dir(&child)?;
    fs::write(child.join("same.txt"), b"child")?;
    fs::write(fixture.usb.path().join("same.txt"), b"root")?;
    fixture.state.refresh()?;
    _keys(
        &mut fixture.state,
        &[
            KeyCode::Down,
            KeyCode::Char(' '),
            KeyCode::Up,
            KeyCode::Enter,
            KeyCode::Char(' '),
            KeyCode::Char('c'),
            KeyCode::Enter,
        ],
    )?;
    assert!(_render(&mut fixture.state)?.contains("Duplicate"));
    assert!(_key(&mut fixture.state, KeyCode::Enter).is_err());
    assert!(!fixture.local.path().join("same.txt").exists());
    _keys(&mut fixture.state, &[KeyCode::Char('s'), KeyCode::Enter])?;
    _finish(&mut fixture.state)?;
    assert_eq!(
        fs::read(fixture.local.path().join("same.txt"))?,
        b"child"
    );
    assert_eq!(
        fs::read(fixture.usb.path().join("same.txt"))?,
        b"root"
    );
    Ok(())
}

#[test]
fn marked_directory_replacement_fails_closed() -> Outcome {
    let mut fixture = _fixture()?;
    let source = fixture.usb.path().join("source");
    fs::create_dir(&source)?;
    fs::write(source.join("same.txt"), b"original")?;
    fixture.state.refresh()?;
    _keys(
        &mut fixture.state,
        &[KeyCode::Enter, KeyCode::Char(' '), KeyCode::Left],
    )?;
    fs::rename(&source, fixture.usb.path().join("original"))?;
    fs::create_dir(&source)?;
    fs::write(source.join("same.txt"), b"replacement")?;
    _key(&mut fixture.state, KeyCode::Tab)?;
    assert!(_key(&mut fixture.state, KeyCode::Char('m')).is_err());
    assert!(fixture.state.popup.is_none());
    assert_eq!(fs::read(source.join("same.txt"))?, b"replacement");
    assert!(!fixture.local.path().join("same.txt").exists());
    Ok(())
}
