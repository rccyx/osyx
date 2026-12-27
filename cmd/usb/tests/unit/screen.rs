use super::{State, draw};
use ratatui::{Terminal, backend::TestBackend};
use std::error::Error;
use tui::{Scene, Theme};

type Outcome = Result<(), Box<dyn Error>>;

#[test]
fn storage_tab_reports_missing_udisks() -> Outcome {
    let mut terminal = Terminal::new(TestBackend::new(100, 26))?;
    let mut state = State::new(true);
    terminal.draw(|frame| {
        draw(
            frame,
            Scene {
                state: &mut state,
                theme: Theme::default(),
            },
        );
    })?;
    assert!(
        terminal
            .backend()
            .to_string()
            .contains("UDisks2 unavailable")
    );
    Ok(())
}

#[test]
fn devices_tab_reports_no_connected_devices() -> Outcome {
    let mut terminal = Terminal::new(TestBackend::new(100, 26))?;
    let mut state = State::new(true);
    state.switch();
    terminal.draw(|frame| {
        draw(
            frame,
            Scene {
                state: &mut state,
                theme: Theme::default(),
            },
        );
    })?;
    let rendered = terminal.backend().to_string();
    assert!(rendered.contains("No USB devices connected"));
    Ok(())
}
