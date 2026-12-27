use super::{
    events::{self, Effect},
    state::State,
    view,
};
use ::tui::Scene;
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
};

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn dashboard_exposes_capacity_browser_health_and_read_only_controls()
-> Outcome {
    let root = tempfile::tempdir()?;
    let mut state = State::new(root.path())?;
    let mut terminal = Terminal::new(TestBackend::new(120, 35))?;
    terminal.draw(|frame| {
        view::draw(
            frame,
            Scene {
                state: &mut state,
                theme: ::tui::Theme::default(),
            },
        );
    })?;
    let screen = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(ratatui::buffer::Cell::symbol)
        .collect::<String>();
    for label in [
        "DISK  read-only",
        "Filesystem capacity",
        "Entry details",
        "Drive / SMART",
        "rescan",
        "cancel",
    ] {
        assert!(screen.contains(label), "missing {label}");
    }
    events::handle(
        &mut state,
        KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE),
    )?;
    assert!(state.details);
    assert!(matches!(
        events::handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE)
        )?,
        Effect::Quit
    ));
    Ok(())
}

#[test]
fn local_filesystem_capacity_keeps_used_available_and_reserved_distinct()
-> Outcome {
    let root = tempfile::tempdir()?;
    let space = crate::filesystem::capacity(root.path())?;
    assert!(space.total > 0);
    assert_eq!(
        space.total,
        space
            .used
            .saturating_add(space.available)
            .saturating_add(space.reserved)
    );
    Ok(())
}
