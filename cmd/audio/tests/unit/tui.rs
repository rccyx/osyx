use super::{
    actions,
    events::{self, Effect},
    state::{Popup, Section, State},
    view,
};
use crate::model::{
    Action, Application, Controls, Device, Snapshot, Target,
};
use ::tui::Scene;
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
};
use std::error::Error;

type Outcome = Result<(), Box<dyn Error>>;

fn _device(id: u32) -> Device {
    Device {
        controls: Controls {
            target: Target::Output(id),
            label: format!("Device {id}"),
            volume: Some(70),
            writable: true,
            muted: false,
        },
        name: format!("output.{id}"),
        default: id == 1,
        card: None,
        ports: Vec::new(),
        details: String::new(),
    }
}

fn _state() -> State {
    let mut state = State::new();
    state.replace(Snapshot {
        server: "Test server".into(),
        outputs: vec![_device(1), _device(2)],
        applications: vec![Application {
            controls: Controls {
                target: Target::Playback(8),
                label: "Music player".into(),
                volume: Some(60),
                writable: true,
                muted: false,
            },
            device: 1,
            media: "Track".into(),
            paused: false,
        }],
        ..Snapshot::default()
    });
    state
}

fn _key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

#[test]
fn default_selection_explicitly_keeps_or_moves_existing_streams() {
    for move_streams in [false, true] {
        let mut state = _state();
        actions::select(&mut state);
        if move_streams {
            events::handle(&mut state, _key(KeyCode::Down));
        }
        let effect = events::handle(&mut state, _key(KeyCode::Enter));
        let applied = matches!(
            effect,
            Some(Effect::Execute(Action::Default {
                target: Target::Output(1),
                move_streams: value,
            })) if value == move_streams
        );
        assert!(applied);
    }
}

#[test]
fn application_selection_moves_only_the_selected_stream() {
    let mut state = _state();
    state.section = Section::Applications;
    actions::select(&mut state);
    events::handle(&mut state, _key(KeyCode::Down));
    assert!(matches!(
        events::handle(&mut state, _key(KeyCode::Enter)),
        Some(Effect::Execute(Action::Move {
            stream: Target::Playback(8),
            device: 2
        }))
    ));
}

#[test]
fn hotplug_preserves_the_selected_device_by_identity() {
    let mut state = _state();
    state.navigate(true);
    let mut snapshot = state.snapshot.clone();
    snapshot.outputs.insert(0, _device(3));
    state.replace(snapshot);
    assert_eq!(
        state.selected().map(|controls| controls.target),
        Some(Target::Output(2))
    );
    let mut snapshot = state.snapshot.clone();
    snapshot
        .outputs
        .retain(|device| device.controls.target != Target::Output(2));
    state.replace(snapshot);
    assert_eq!(
        state.selected().map(|controls| controls.target),
        Some(Target::Output(3))
    );
}

#[test]
fn unavailable_ports_cannot_be_applied() {
    let mut state = _state();
    state.popup = Some(Popup::Choices {
        title: "Ports".into(),
        rows: vec![super::state::OptionRow {
            label: "Unavailable".into(),
            available: false,
            action: Action::Port(
                Target::Output(1),
                "unavailable".into(),
            ),
        }],
        selection: ratatui::widgets::ListState::default()
            .with_selected(Some(0)),
    });
    assert!(
        events::handle(&mut state, _key(KeyCode::Enter)).is_none()
    );
    assert!(state.popup.is_some());
}

#[test]
fn screen_displays_discovered_names_routing_and_mute_state() -> Outcome
{
    let mut state = _state();
    if let Some(device) = state.snapshot.outputs.first_mut() {
        device.controls.muted = true;
    }
    let mut terminal = Terminal::new(TestBackend::new(110, 35))?;
    terminal.draw(|frame| {
        view::draw(
            frame,
            Scene {
                state: &mut state,
                theme: ::tui::Theme::default(),
            },
        );
    })?;
    let text = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(ratatui::buffer::Cell::symbol)
        .collect::<String>();
    for expected in [
        "Device 1",
        "Device 2",
        "Music player",
        "playback → Device 1",
        "muted",
        "70%",
    ] {
        assert!(text.contains(expected), "missing {expected}");
    }
    Ok(())
}
