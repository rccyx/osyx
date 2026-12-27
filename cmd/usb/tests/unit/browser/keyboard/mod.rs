mod deletion;
mod marks;
mod transfer;

use super::{ListState, Pane, PathBuf};
use crate::browser::{State, popup, view};
use ratatui::{
    Terminal,
    backend::TestBackend,
    buffer::{Buffer, Cell},
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    style::{Color, Style},
};
use std::{
    error::Error,
    fs::{self, File},
    os::unix::fs::symlink,
    path::Path,
    thread,
    time::{Duration, Instant},
};
use tempfile::TempDir;

type Outcome<T = ()> = Result<T, Box<dyn Error>>;

#[derive(Clone, Copy)]
struct Label<'a> {
    row: u16,
    name: &'a str,
}

struct Fixture {
    local: TempDir,
    usb: TempDir,
    state: State,
}

fn _pane(path: &Path) -> Outcome<Pane> {
    let root = File::open(path)?;
    let mut pane = Pane {
        root: path.to_path_buf(),
        relative: PathBuf::new(),
        dir: root.try_clone()?,
        rows: Vec::new(),
        cursor: ListState::default(),
        readonly: false,
        _root: root,
        _usb: true,
    };
    pane.reload()?;
    Ok(pane)
}

fn _fixture() -> Outcome<Fixture> {
    let local = tempfile::tempdir()?;
    let usb = tempfile::tempdir()?;
    let state = State {
        panes: [_pane(local.path())?, _pane(usb.path())?],
        active: 1,
        marked: Vec::new(),
        popup: None,
        progress: String::new(),
        message: String::new(),
        task: None,
        error: false,
    };
    Ok(Fixture { local, usb, state })
}

fn _key(state: &mut State, code: KeyCode) -> Outcome {
    let key = KeyEvent::new(code, KeyModifiers::NONE);
    if state.popup.is_some() {
        popup::key(state, key)?;
    } else {
        state.key(key)?;
    }
    Ok(())
}

fn _keys(state: &mut State, keys: &[KeyCode]) -> Outcome {
    for key in keys {
        _key(state, *key)?;
    }
    Ok(())
}

fn _finish(state: &mut State) -> Outcome {
    let started = Instant::now();
    while state.task.is_some() {
        if started.elapsed() >= Duration::from_secs(5) {
            return Err("file worker timed out".into());
        }
        state.tick();
        thread::sleep(Duration::from_millis(5));
    }
    if state.error {
        return Err(state.message.clone().into());
    }
    Ok(())
}

fn _render(state: &mut State) -> Outcome<String> {
    let mut terminal = Terminal::new(TestBackend::new(120, 30))?;
    terminal.draw(|frame| {
        view::draw(
            frame,
            tui::Scene {
                state,
                theme: tui::Theme::default(),
            },
        );
    })?;
    Ok(terminal.backend().to_string())
}

// the colors of the cells that spell a name in the usb pane
fn _colors(buffer: &Buffer, label: Label<'_>) -> Outcome<Vec<Color>> {
    let text: String = (61..119)
        .filter_map(|x| buffer.cell((x, label.row)))
        .map(Cell::symbol)
        .collect();
    let offset = text.find(label.name).ok_or("missing filename")?;
    let cells = text
        .get(..offset)
        .ok_or("invalid filename offset")?
        .chars()
        .count();
    let start = 61_u16.saturating_add(u16::try_from(cells)?);
    let end = start.saturating_add(u16::try_from(label.name.len())?);
    (start..end)
        .map(|x| {
            let cell = buffer.cell((x, label.row));
            cell.map(|cell| cell.fg)
                .ok_or_else(|| "missing file cell".into())
        })
        .collect()
}

#[test]
fn delete_requires_enter_and_escape_preserves_file() -> Outcome {
    let mut fixture = _fixture()?;
    let path = fixture.usb.path().join("remove.txt");
    fs::write(&path, b"data")?;
    fixture.state.refresh()?;
    _key(&mut fixture.state, KeyCode::Char('d'))?;
    assert!(path.exists());
    _key(&mut fixture.state, KeyCode::Esc)?;
    assert!(path.exists());
    _key(&mut fixture.state, KeyCode::Char('d'))?;
    _key(&mut fixture.state, KeyCode::Enter)?;
    fixture
        .state
        .task
        .take()
        .ok_or("missing confirmed worker")?
        .finish()?;
    assert!(!path.exists());
    Ok(())
}

#[test]
fn creates_and_renames_folder_with_keyboard() -> Outcome {
    let mut fixture = _fixture()?;
    _key(&mut fixture.state, KeyCode::Char('n'))?;
    for ch in "old".chars() {
        _key(&mut fixture.state, KeyCode::Char(ch))?;
    }
    assert!(!fixture.usb.path().join("old").exists());
    _key(&mut fixture.state, KeyCode::Enter)?;
    assert!(fixture.usb.path().join("old").is_dir());
    _key(&mut fixture.state, KeyCode::Char('r'))?;
    popup::key(
        &mut fixture.state,
        KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL),
    )?;
    for ch in "new".chars() {
        _key(&mut fixture.state, KeyCode::Char(ch))?;
    }
    _key(&mut fixture.state, KeyCode::Enter)?;
    assert!(fixture.usb.path().join("new").is_dir());
    assert!(!fixture.usb.path().join("old").exists());
    Ok(())
}

#[test]
fn file_rows_inherit_live_foreground_without_color_overrides()
-> Outcome {
    let mut fixture = _fixture()?;
    fs::create_dir(fixture.usb.path().join("folder"))?;
    fs::write(fixture.usb.path().join("main.rs"), b"source")?;
    symlink("main.rs", fixture.usb.path().join("alias"))?;
    fixture.state.refresh()?;
    _key(&mut fixture.state, KeyCode::Char(' '))?;
    let mut terminal = Terminal::new(TestBackend::new(120, 30))?;
    for foreground in
        [Color::Rgb(160, 200, 210), Color::Rgb(230, 180, 200)]
    {
        let theme = tui::Theme {
            foreground,
            ..tui::Theme::default()
        };
        terminal.draw(|frame| {
            // Match the foreground initialization in tui::Session::draw.
            let area = frame.area();
            frame
                .buffer_mut()
                .set_style(area, Style::new().fg(foreground));
            view::draw(
                frame,
                tui::Scene {
                    state: &mut fixture.state,
                    theme,
                },
            );
        })?;
        let buffer = terminal.backend().buffer();
        let rendered = terminal.backend().to_string();
        assert!(rendered.contains("[✓] folder/"));
        assert!(rendered.contains("[ ] alias @"));
        assert!(rendered.contains("[ ] main.rs"));
        for (row, name) in
            [(2, "folder/"), (3, "alias @"), (4, "main.rs")]
        {
            let colors = _colors(buffer, Label { row, name })?;
            assert!(colors.iter().all(|color| *color == foreground));
        }
    }
    Ok(())
}

#[test]
fn delete_key_opens_permanent_deletion_review() -> Outcome {
    let mut fixture = _fixture()?;
    fs::create_dir(fixture.usb.path().join("folder"))?;
    fs::write(fixture.usb.path().join("main.rs"), b"source")?;
    fixture.state.refresh()?;
    let mut terminal = Terminal::new(TestBackend::new(120, 30))?;
    terminal.draw(|frame| {
        view::draw(
            frame,
            tui::Scene {
                state: &mut fixture.state,
                theme: tui::Theme::default(),
            },
        );
    })?;
    let rendered = terminal.backend().to_string();
    assert!(rendered.contains("[ ] folder/"));
    assert!(rendered.contains("[ ] main.rs"));
    assert!(rendered.contains("d delete"));
    _key(&mut fixture.state, KeyCode::Char('d'))?;
    terminal.draw(|frame| {
        view::draw(
            frame,
            tui::Scene {
                state: &mut fixture.state,
                theme: tui::Theme::default(),
            },
        );
    })?;
    let rendered = terminal.backend().to_string();
    assert!(rendered.contains("Review permanent deletion"));
    assert!(rendered.contains("folder/"));
    assert!(rendered.contains("Enter permanently delete"));
    Ok(())
}
