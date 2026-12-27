use super::{
    actions,
    state::{OptionRow, Popup, State},
};
use crate::model::Action;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use tui::Movement;

pub(super) enum Effect {
    Quit,
    Execute(Action),
}

const HELP: &str = "↑↓ / j k    Select\n\
    Tab         Switch section\n\
    ←→ / - +    Change volume by 5%\n\
    m           Toggle mute\n\
    Enter       Set default / move application\n\
    p           Select device port\n\
    c           Select card profile (including off)\n\
    v           Show details\n\
    t           Record selected/default microphone, stop test\n\
    Space       Replay test through default output\n\
    x           Discard test recording\n\
    r           Refresh / reconnect\n\
    R           Restart audio services\n\
    q / Esc     Quit\n\n\
    Microphone tests stay in memory until discarded or you quit.";

pub(super) fn handle(
    state: &mut State,
    key: KeyEvent,
) -> Option<Effect> {
    if tui::is_interrupt(key) {
        return Some(Effect::Quit);
    }
    if state.popup.is_some() {
        return _popup(state, key.code);
    }
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => {
            return Some(Effect::Quit);
        }
        KeyCode::Down | KeyCode::Char('j') => state.navigate(true),
        KeyCode::Up | KeyCode::Char('k') => state.navigate(false),
        KeyCode::Tab => state.section = state.section.next(),
        KeyCode::Char('?') => {
            state.popup = Some(Popup::Text(HELP.into()));
        }
        _ if state.busy => {}
        _ => return _action(state, key.code).map(Effect::Execute),
    }
    None
}

fn _action(state: &mut State, key: KeyCode) -> Option<Action> {
    match key {
        KeyCode::Enter => actions::select(state),
        KeyCode::Char('p') => actions::ports(state),
        KeyCode::Char('c') => actions::cards(state),
        KeyCode::Char('v') => actions::details(state),
        KeyCode::Char('t') => return Some(actions::recording(state)),
        KeyCode::Char(' ') => return Some(Action::Play),
        KeyCode::Char('x') => return Some(Action::Discard),
        KeyCode::Char('R') => _restart(state),
        _ => return _control(state, key),
    }
    None
}

fn _restart(state: &mut State) {
    let row = OptionRow {
        label: "Restart PipeWire and WirePlumber".into(),
        action: Action::Restart,
        available: true,
    };
    let title =
        "Restart audio services? Active audio will be interrupted.";
    actions::choices(
        state,
        actions::ChoiceRows {
            title: title.into(),
            rows: vec![row],
        },
    );
}

fn _control(state: &State, key: KeyCode) -> Option<Action> {
    if key == KeyCode::Char('r') {
        return Some(Action::Refresh);
    }
    let controls = state.selected()?;
    match key {
        KeyCode::Char('m') => {
            Some(Action::Mute(controls.target, !controls.muted))
        }
        KeyCode::Right | KeyCode::Char('+' | '=')
            if controls.writable =>
        {
            Some(Action::Volume(
                controls.target,
                controls.volume?.saturating_add(5).min(150),
            ))
        }
        KeyCode::Left | KeyCode::Char('-') if controls.writable => {
            Some(Action::Volume(
                controls.target,
                controls.volume?.saturating_sub(5),
            ))
        }
        _ => None,
    }
}

fn _popup(state: &mut State, key: KeyCode) -> Option<Effect> {
    if matches!(key, KeyCode::Esc | KeyCode::Char('q')) {
        state.popup = None;
        return None;
    }
    let forward = match key {
        KeyCode::Down | KeyCode::Char('j') => Some(true),
        KeyCode::Up | KeyCode::Char('k') => Some(false),
        _ => None,
    };
    match state.popup.as_mut()? {
        Popup::Choices {
            rows, selection, ..
        } => {
            if let Some(forward) = forward {
                tui::navigate(
                    selection,
                    Movement {
                        count: rows.len(),
                        forward,
                        wrap: true,
                    },
                );
            }
            if key != KeyCode::Enter || state.busy {
                return None;
            }
            let row = rows.get(selection.selected()?)?;
            if !row.available {
                return None;
            }
            let action = row.action.clone();
            state.popup = None;
            Some(Effect::Execute(action))
        }
        Popup::Cards(selection) => {
            if let Some(forward) = forward {
                tui::navigate(
                    selection,
                    Movement {
                        count: state.snapshot.cards.len(),
                        forward,
                        wrap: true,
                    },
                );
            }
            if key == KeyCode::Enter {
                let index = selection.selected()?;
                actions::profiles(state, index);
            }
            None
        }
        Popup::Text(_) => {
            if key == KeyCode::Enter {
                state.popup = None;
            }
            None
        }
    }
}
