use super::{
    events::{self, Edit, Effect, Intent},
    form::Form,
    state::{Message, State},
    view,
};
use crate::{
    profile::{Name, Source},
    tunnel::{Status, status::Peer},
};
use ::tui::Scene;
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
};
use std::{
    error::Error,
    path::{Path, PathBuf},
};

type Outcome = Result<(), Box<dyn Error>>;

const CONFIG: &str = "[Interface]\r\nPrivateKey = yAnz5TF+lXXJte14tji3zlMNq+hd2rYUIgJBgB3fBmk=\r\n[Peer]\r\nPublicKey = xTIBA5rboUvnH4htodjb6e697QjLERt1NAB4mZqp8Dg=\r\n";

#[test]
fn enter_connects_the_selected_profile() -> Outcome {
    let mut state = _profiles()?;
    events::handle(&mut state, _key(KeyCode::Down));
    let intent = events::handle(&mut state, _key(KeyCode::Enter));
    assert!(matches!(
        intent,
        Some(Intent::Act(Effect::Connect(name))) if name.as_str() == "ca-toronto"
    ));
    assert!(_screen(&mut state)?.contains("Selected: ca-toronto"));
    Ok(())
}

#[test]
fn removal_needs_two_confirmations_and_shows_the_file() -> Outcome {
    let mut state = _profiles()?;
    let review = events::handle(&mut state, _key(KeyCode::Char('r')));
    assert!(matches!(
        review,
        Some(Intent::Act(Effect::Review(name))) if name.as_str() == "ro-bucharest"
    ));
    state.form = Some(Form::remove(
        Name::parse("ro-bucharest")?,
        PathBuf::from(
            "/home/x/.local/share/yx-secrets/vpn/ro-bucharest.gpg",
        ),
    ));
    assert!(_screen(&mut state)?.contains("ro-bucharest.gpg"));
    assert!(
        events::handle(&mut state, _key(KeyCode::Enter)).is_none()
    );
    assert!(
        events::handle(&mut state, _key(KeyCode::Char('y')))
            .is_none()
    );
    assert!(_screen(&mut state)?.contains("Second confirmation"));
    let removal =
        events::handle(&mut state, _key(KeyCode::Char('y')));
    assert!(matches!(
        removal,
        Some(Intent::Act(Effect::Edit(Edit::Remove(name)))) if name.as_str() == "ro-bucharest"
    ));
    Ok(())
}

#[test]
fn declining_removal_closes_the_review() -> Outcome {
    let mut state = _profiles()?;
    state.form = Some(Form::remove(
        Name::parse("ro-bucharest")?,
        PathBuf::from("/tmp/ro-bucharest.gpg"),
    ));
    events::handle(&mut state, _key(KeyCode::Char('y')));
    assert!(
        events::handle(&mut state, _key(KeyCode::Char('n')))
            .is_none()
    );
    assert!(state.form.is_none());
    Ok(())
}

#[test]
fn pasted_config_is_kept_whole_and_never_drawn() -> Outcome {
    let mut state = _profiles()?;
    events::handle(&mut state, _key(KeyCode::Char('a')));
    for ch in "nl-amsterdam".chars() {
        events::handle(&mut state, _key(KeyCode::Char(ch)));
    }
    events::handle(&mut state, _key(KeyCode::Tab));
    state.paste(CONFIG);
    let screen = _screen(&mut state)?;
    assert!(screen.contains("4 lines"));
    assert!(!screen.contains("yAnz5TF"));
    let submitted = events::handle(&mut state, _key(KeyCode::Enter));
    let Some(Intent::Act(Effect::Edit(Edit::Add(addition)))) =
        submitted
    else {
        return Err("paste didn't submit an addition".into());
    };
    assert_eq!(addition.name.as_str(), "nl-amsterdam");
    let Source::Pasted(config) = addition.source else {
        return Err("pasted config became a path".into());
    };
    assert_eq!(
        config.as_slice(),
        CONFIG.replace("\r\n", "\n").as_bytes()
    );
    Ok(())
}

#[test]
fn single_line_paste_fills_the_path() -> Outcome {
    let mut state = _profiles()?;
    events::handle(&mut state, _key(KeyCode::Char('a')));
    events::handle(&mut state, _key(KeyCode::Char('x')));
    events::handle(&mut state, _key(KeyCode::Tab));
    state.paste("/tmp/wg proton/x.conf");
    let submitted = events::handle(&mut state, _key(KeyCode::Enter));
    let Some(Intent::Act(Effect::Edit(Edit::Add(addition)))) =
        submitted
    else {
        return Err("path didn't submit an addition".into());
    };
    assert!(matches!(
        addition.source,
        Source::File(path) if path == Path::new("/tmp/wg proton/x.conf")
    ));
    Ok(())
}

#[test]
fn invalid_name_stays_in_the_form() -> Outcome {
    let mut state = _profiles()?;
    events::handle(&mut state, _key(KeyCode::Char('a')));
    events::handle(&mut state, _key(KeyCode::Char('/')));
    assert!(
        events::handle(&mut state, _key(KeyCode::Enter)).is_none()
    );
    assert!(_screen(&mut state)?.contains("invalid name"));
    Ok(())
}

#[test]
fn shift_r_renames_from_the_selected_name() -> Outcome {
    let mut state = _profiles()?;
    let shift =
        KeyEvent::new(KeyCode::Char('R'), KeyModifiers::SHIFT);
    events::handle(&mut state, shift);
    assert!(_screen(&mut state)?.contains("Rename profile"));
    for _ in "bucharest".chars() {
        events::handle(&mut state, _key(KeyCode::Backspace));
    }
    for ch in "constanta".chars() {
        events::handle(&mut state, _key(KeyCode::Char(ch)));
    }
    let submitted = events::handle(&mut state, _key(KeyCode::Enter));
    assert!(matches!(
        submitted,
        Some(Intent::Act(Effect::Edit(Edit::Rename(rename))))
            if rename.from.as_str() == "ro-bucharest"
                && rename.to.as_str() == "ro-constanta"
    ));
    Ok(())
}

#[test]
fn escape_cancels_a_form_without_an_operation() -> Outcome {
    let mut state = _profiles()?;
    events::handle(&mut state, _key(KeyCode::Char('a')));
    assert!(events::handle(&mut state, _key(KeyCode::Esc)).is_none());
    assert!(state.form.is_none());
    assert!(state.task.is_none());
    Ok(())
}

#[test]
fn uninitialized_store_points_to_initialization() -> Outcome {
    let mut state = State::new();
    state.load_profiles(Ok(None));
    assert!(_screen(&mut state)?.contains("i: initialize"));
    Ok(())
}

#[test]
fn status_shows_handshake_and_traffic_without_claiming_connectivity()
-> Outcome {
    let mut state = _profiles()?;
    state.status = Some(Status {
        profile: Some("ro-bucharest".into()),
        peers: vec![Peer {
            endpoint: "185.159.158.1:51820".into(),
            received: 1024,
            sent: 2048,
            ..Peer::default()
        }],
    });
    let screen = _screen(&mut state)?;
    for text in [
        "Active profile: ro-bucharest",
        "185.159.158.1:51820",
        "Handshake: never",
        "1.0 KiB",
        "2.0 KiB",
    ] {
        assert!(screen.contains(text), "missing {text}");
    }
    assert!(!screen.contains("internet reachable"));
    Ok(())
}

#[test]
fn failed_refresh_marks_the_previous_status_stale() -> Outcome {
    let mut state = _profiles()?;
    state.status = Some(Status {
        profile: Some("ro-bucharest".into()),
        peers: Vec::new(),
    });
    state.observe(Err("sudo authentication expired".into()));
    let screen = _screen(&mut state)?;
    assert!(screen.contains("Status unavailable"));
    assert!(screen.contains("sudo authentication expired"));
    assert!(screen.contains("Last successful observation (stale)"));
    Ok(())
}

#[test]
fn activity_preserves_multiline_failure_chains() -> Outcome {
    let mut state = _profiles()?;
    state.log(Message::Error(
        "wg-quick failed\n  resolvconf: command not found".into(),
    ));
    let screen = _screen(&mut state)?;
    assert!(screen.contains("wg-quick failed"));
    assert!(screen.contains("resolvconf: command not found"));
    Ok(())
}

#[test]
fn repeated_errors_are_displayed_once() -> Outcome {
    let mut state = _profiles()?;
    state.observe(Err("authentication expired".into()));
    state.log(Message::Error("authentication expired".into()));
    assert_eq!(
        _screen(&mut state)?
            .matches("authentication expired")
            .count(),
        1
    );
    Ok(())
}

#[test]
fn quitting_waits_for_a_running_operation() -> Outcome {
    let mut state = _profiles()?;
    state.task = Some(super::state::Task {
        handle: std::thread::spawn(|| super::worker::Completion {
            operation: Ok(None),
            status: Ok(Status::default()),
            profiles: Ok(Some(Vec::new())),
        }),
        label: "Disconnecting".into(),
    });
    assert!(
        events::handle(&mut state, _key(KeyCode::Char('q')))
            .is_none()
    );
    assert!(_screen(&mut state)?.contains("wait for Disconnecting"));
    Ok(())
}

fn _profiles() -> Result<State, Box<dyn Error>> {
    let mut state = State::new();
    state.load_profiles(Ok(Some(vec![
        Name::parse("ro-bucharest")?,
        Name::parse("ca-toronto")?,
    ])));
    state.selection.select(Some(0));
    Ok(state)
}

fn _key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn _screen(state: &mut State) -> Result<String, Box<dyn Error>> {
    let mut terminal = Terminal::new(TestBackend::new(110, 40))?;
    terminal.draw(|frame| {
        view::draw(
            frame,
            Scene {
                state,
                theme: ::tui::Theme::default(),
            },
        );
    })?;
    Ok(terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(ratatui::buffer::Cell::symbol)
        .collect())
}
