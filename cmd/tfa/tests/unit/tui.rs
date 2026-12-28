use super::{
    events::{self, Effect},
    form::Form,
    state::{Popup, State},
    view,
};
use crate::otp::Secret;
use ::tui::Scene;
use gpg_store::{InvalidName, Key, Name};
use std::error::Error;

type Outcome = Result<(), Box<dyn Error>>;
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    widgets::ListState,
};

fn _state() -> Result<State, InvalidName> {
    let mut state = State::new();
    state.load(
        ["personal", "work"]
            .into_iter()
            .map(Name::parse)
            .collect::<Result<_, _>>()?,
    );
    Ok(state)
}

fn _key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

#[test]
fn selecting_another_account_locks_the_current_secret() -> Outcome {
    let mut state = _state()?;
    state.unlock(Secret::decode("JBSWY3DPEHPK3PXP")?)?;
    assert!(state.code.is_some());
    state.navigate(true);
    assert!(state.code.is_none());
    assert_eq!(
        state.selected().ok_or("selection missing")?.as_str(),
        "work"
    );
    Ok(())
}

#[test]
fn enter_unlocks_then_copies() -> Outcome {
    let mut state = _state()?;
    assert!(matches!(
        events::handle(&mut state, _key(KeyCode::Enter)),
        Some(Effect::Unlock(name)) if name.as_str() == "personal"
    ));
    state.unlock(Secret::decode("JBSWY3DPEHPK3PXP")?)?;
    assert!(matches!(
        events::handle(&mut state, _key(KeyCode::Enter)),
        Some(Effect::Copy)
    ));
    events::handle(&mut state, _key(KeyCode::Char('l')));
    assert!(state.code.is_none());
    Ok(())
}

#[test]
fn key_selection_requires_a_second_explicit_confirmation() -> Outcome
{
    let mut state = _state()?;
    state.popup = Some(Popup::Keys {
        keys: vec![Key {
            fingerprint: "A".repeat(40),
            identity: "Example key".into(),
            usable: true,
        }],
        selection: ListState::default().with_selected(Some(0)),
    });
    assert!(
        events::handle(&mut state, _key(KeyCode::Enter)).is_none()
    );
    assert!(matches!(state.popup, Some(Popup::Initialize(_))));
    let effect = events::handle(&mut state, _key(KeyCode::Char('y')));
    let confirmed = matches!(
        effect,
        Some(Effect::Initialize(fingerprint)) if fingerprint == "A".repeat(40)
    );
    assert!(confirmed);
    Ok(())
}

#[test]
fn secret_entry_is_masked_in_the_rendered_screen() -> Outcome {
    let mut state = _state()?;
    let mut form = Form::new(None);
    form.focus_secret = true;
    form.append("JBSWY3DPEHPK3PXP");
    state.popup = Some(Popup::Edit(form));
    let mut terminal = Terminal::new(TestBackend::new(110, 28))?;
    terminal.draw(|frame| {
        view::draw(
            frame,
            Scene {
                state: &mut state,
                theme: ::tui::Theme::default(),
            },
        );
    })?;
    let text: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(ratatui::buffer::Cell::symbol)
        .collect();
    assert!(!text.contains("JBSWY3DPEHPK3PXP"));
    assert!(text.contains("••••"));
    Ok(())
}

#[test]
fn removal_requires_confirmation() -> Outcome {
    let mut state = _state()?;
    assert!(
        events::handle(&mut state, _key(KeyCode::Char('d')))
            .is_none()
    );
    assert!(
        events::handle(&mut state, _key(KeyCode::Char('n')))
            .is_none()
    );
    assert!(state.popup.is_none());
    Ok(())
}
