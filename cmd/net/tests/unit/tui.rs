use super::{
    Error, actions,
    events::{self, Effect},
    popup::Popup,
    state::{State, Tab},
    view,
};
use crate::model::{
    Device, DeviceAction, Known, Network, ProfileAction, Request,
    Security, Signal, Snapshot,
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers},
};
use tui::{Scene, Theme};

type Outcome = Result<(), Box<dyn std::error::Error>>;

fn _device(name: &str) -> Device {
    Device {
        path: format!("/{name}"),
        name: name.into(),
        address: format!("mac-{name}"),
        powered: true,
        mode: "station".into(),
        station: true,
    }
}

fn _network(name: &str, device: &Device) -> Network {
    Network {
        path: format!("{}/{}", device.path, name),
        device: device.path.clone(),
        name: name.into(),
        security: Security::Psk,
        signal: Some(Signal::Dbm(-4200)),
        connected: false,
        known: None,
    }
}

fn _snapshot() -> Snapshot {
    let device = _device("wlan0");
    Snapshot {
        networks: vec![
            _network("Home", &device),
            _network("Office", &device),
        ],
        devices: vec![device],
        known: vec![Known {
            path: "/known".into(),
            name: "Home".into(),
            security: Security::Psk,
            hidden: false,
            autoconnect: true,
            last_connected: None,
        }],
        links: Vec::new(),
    }
}

fn _action(effect: &Effect) -> Option<&DeviceAction> {
    match effect {
        Effect::Run(request) => match &**request {
            Request::Device { action, .. } => Some(action),
            Request::Profile(_) => None,
        },
        _ => None,
    }
}

fn _key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

#[test]
fn selection_survives_signal_reordering() -> Outcome {
    let mut state = State::new(None, Tab::Networks);
    let mut snapshot = _snapshot();
    state.replace(snapshot.clone());
    state.navigate(true);
    assert_eq!(
        state.network().ok_or("network missing")?.name,
        "Office"
    );
    snapshot.networks.reverse();
    state.replace(snapshot);
    assert_eq!(
        state.network().ok_or("selection missing")?.name,
        "Office"
    );
    Ok(())
}

#[test]
fn enter_connects_and_right_arrow_switches_tab() -> Outcome {
    let mut state = State::new(None, Tab::Networks);
    state.replace(_snapshot());
    let effect = events::handle(&mut state, _key(KeyCode::Enter))?;
    assert!(matches!(
        _action(&effect),
        Some(DeviceAction::Connect(network)) if network.name == "Home"
    ));
    assert!(matches!(
        events::handle(&mut state, _key(KeyCode::Right))?,
        Effect::None
    ));
    assert!(state.tab == Tab::Saved);
    Ok(())
}

#[test]
fn devices_tab_ignores_saved_profile_actions() -> Outcome {
    let mut state = State::new(None, Tab::Networks);
    state.replace(_snapshot());
    for _ in 0..2 {
        events::handle(&mut state, _key(KeyCode::Tab))?;
    }
    assert!(state.tab == Tab::Devices);
    for key in ['f', 't'] {
        assert!(matches!(
            events::handle(&mut state, _key(KeyCode::Char(key)))?,
            Effect::None
        ));
    }
    assert!(state.popup.is_none());
    events::handle(&mut state, _key(KeyCode::Tab))?;
    assert!(state.tab == Tab::Networks);
    Ok(())
}

#[test]
fn saved_tab_targets_the_selected_profile_path() -> Outcome {
    let mut snapshot = _snapshot();
    let profile =
        snapshot.known.first_mut().ok_or("profile missing")?;
    profile.name = "Venue profile".into();
    let mut state = State::new(None, Tab::Saved);
    state.replace(snapshot);
    let effect = events::handle(&mut state, _key(KeyCode::Enter))?;
    assert!(matches!(
        _action(&effect),
        Some(DeviceAction::ConnectSaved(profile)) if profile.path == "/known"
    ));
    Ok(())
}

#[test]
fn qr_on_networks_requires_the_highlighted_network_to_be_connected()
-> Outcome {
    let mut snapshot = _snapshot();
    snapshot
        .networks
        .first_mut()
        .ok_or("network missing")?
        .connected = true;
    let mut state = State::new(None, Tab::Networks);
    state.replace(snapshot);
    let qr = KeyCode::Char('c');
    let effect = events::handle(&mut state, _key(qr))?;
    let Some(DeviceAction::Share(share)) = _action(&effect) else {
        return Err("expected a connected share".into());
    };
    let selected =
        share.selected.as_ref().ok_or("selection missing")?;
    assert_eq!(selected.name, "Home");
    events::handle(&mut state, _key(KeyCode::Down))?;
    assert!(events::handle(&mut state, _key(qr)).is_err());
    assert!(
        events::handle(&mut state, _key(KeyCode::Char('d'))).is_err()
    );
    Ok(())
}

#[test]
fn qr_on_saved_targets_the_exact_profile_without_an_interface()
-> Outcome {
    let mut snapshot = _snapshot();
    let mut profile =
        snapshot.known.first().ok_or("profile missing")?.clone();
    profile.path = "/other".into();
    snapshot.known.push(profile);
    snapshot.devices.clear();
    snapshot.networks.clear();
    let mut state = State::new(None, Tab::Saved);
    state.replace(snapshot);
    events::handle(&mut state, _key(KeyCode::Down))?;
    let effect =
        events::handle(&mut state, _key(KeyCode::Char('c')))?;
    assert!(matches!(
        &effect,
        Effect::Run(request) if matches!(
            &**request,
            Request::Profile(ProfileAction::Share(profile))
                if profile.path == "/other"
        )
    ));
    Ok(())
}

#[test]
fn forget_requires_review_and_escape_does_not_delete() -> Outcome {
    let mut state = State::new(None, Tab::Saved);
    state.replace(_snapshot());
    assert!(matches!(
        events::handle(&mut state, _key(KeyCode::Char('f')))?,
        Effect::None
    ));
    assert!(matches!(
        &state.popup,
        Some(Popup::Confirm {
            request: Request::Profile(ProfileAction::Forget(known)),
            ..
        }) if known.name == "Home"
    ));
    assert!(matches!(
        events::handle(&mut state, _key(KeyCode::Esc))?,
        Effect::None
    ));
    assert!(state.popup.is_none());
    Ok(())
}

#[test]
fn stale_snapshot_prevents_mutations() {
    let mut state = State::new(None, Tab::Networks);
    state.replace(_snapshot());
    state.stale = Some("iwd stopped".into());
    assert!(matches!(
        actions::device(&state, DeviceAction::Power(false)),
        Err(Error::Stale)
    ));
}

#[test]
fn adapter_switch_filters_networks() -> Outcome {
    let mut snapshot = _snapshot();
    let second = _device("wlan1");
    snapshot.networks.push(_network("Guest", &second));
    snapshot.devices.push(second);
    let mut state = State::new(None, Tab::Networks);
    state.replace(snapshot);
    state.next_device();
    assert_eq!(state.visible().count(), 1);
    assert_eq!(
        state.network().ok_or("network missing")?.name,
        "Guest"
    );
    Ok(())
}

#[test]
fn hidden_form_cannot_submit_to_a_replacement_adapter() -> Outcome {
    let mut state = State::new(None, Tab::Networks);
    state.replace(_snapshot());
    events::handle(&mut state, _key(KeyCode::Char('h')))?;
    events::handle(&mut state, Event::Paste("Hidden".into()))?;
    state.replace(Snapshot {
        devices: vec![_device("wlan1")],
        ..Snapshot::default()
    });
    assert!(matches!(
        actions::submit(&mut state),
        Err(Error::InterfaceGone)
    ));
    Ok(())
}

#[test]
fn dashboard_renders_shared_panels_without_hardware() -> Outcome {
    let mut state = State::new(None, Tab::Networks);
    state.replace(_snapshot());
    let mut terminal = Terminal::new(TestBackend::new(100, 30))?;
    terminal.draw(|frame| {
        view::draw(
            frame,
            Scene {
                state: &mut state,
                theme: Theme::default(),
            },
        );
    })?;
    let frame = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(ratatui::buffer::Cell::symbol)
        .collect::<String>();
    assert!(frame.contains("Available networks"));
    assert!(frame.contains("Connection / details"));
    assert!(frame.contains("Home"));
    Ok(())
}
