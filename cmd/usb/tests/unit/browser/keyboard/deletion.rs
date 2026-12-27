use super::{_finish, _fixture, _key, _keys, _render, Outcome};
use ratatui::crossterm::event::KeyCode;
use std::fs;

#[test]
fn delete_reviews_all_marks_and_deduplicates_marked_children()
-> Outcome {
    let mut fixture = _fixture()?;
    fs::create_dir(fixture.usb.path().join("folder"))?;
    fs::write(fixture.usb.path().join("folder/item.txt"), b"child")?;
    fs::write(fixture.usb.path().join("keep.txt"), b"keep")?;
    fs::write(fixture.local.path().join("delete.txt"), b"local")?;
    fs::write(fixture.local.path().join("keep.txt"), b"keep")?;
    fixture.state.refresh()?;
    _keys(
        &mut fixture.state,
        &[
            KeyCode::Char(' '),
            KeyCode::Enter,
            KeyCode::Char(' '),
            KeyCode::Left,
            KeyCode::Tab,
            KeyCode::Char(' '),
            KeyCode::Char('d'),
        ],
    )?;
    let rendered = _render(&mut fixture.state)?;
    assert!(rendered.contains("2 selected"));
    assert!(rendered.contains(
        &fixture.usb.path().join("folder").display().to_string()
    ));
    assert!(
        rendered.contains(
            &fixture
                .local
                .path()
                .join("delete.txt")
                .display()
                .to_string()
        )
    );
    _key(&mut fixture.state, KeyCode::Esc)?;
    assert_eq!(fixture.state.marked_count(), 3);
    _keys(&mut fixture.state, &[KeyCode::Char('d'), KeyCode::Enter])?;
    _finish(&mut fixture.state)?;
    assert!(!fixture.usb.path().join("folder").exists());
    assert!(!fixture.local.path().join("delete.txt").exists());
    assert_eq!(
        fs::read(fixture.local.path().join("keep.txt"))?,
        b"keep"
    );
    assert_eq!(
        fs::read(fixture.usb.path().join("keep.txt"))?,
        b"keep"
    );
    Ok(())
}

#[test]
fn delete_from_two_panes_checks_all_groups_before_removing_anything()
-> Outcome {
    let mut fixture = _fixture()?;
    fs::write(fixture.usb.path().join("a.txt"), b"USB")?;
    fs::write(fixture.local.path().join("b.txt"), b"local")?;
    fixture.state.refresh()?;
    _keys(
        &mut fixture.state,
        &[
            KeyCode::Char(' '),
            KeyCode::Tab,
            KeyCode::Char(' '),
            KeyCode::Char('d'),
        ],
    )?;
    fs::rename(
        fixture.local.path().join("b.txt"),
        fixture.local.path().join("original"),
    )?;
    fs::write(fixture.local.path().join("b.txt"), b"replacement")?;
    _key(&mut fixture.state, KeyCode::Enter)?;
    assert!(_finish(&mut fixture.state).is_err());
    assert_eq!(fs::read(fixture.usb.path().join("a.txt"))?, b"USB");
    assert_eq!(
        fs::read(fixture.local.path().join("b.txt"))?,
        b"replacement"
    );
    Ok(())
}
