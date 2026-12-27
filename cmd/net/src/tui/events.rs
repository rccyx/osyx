use super::{
    Error, actions,
    error::NoInterfaceSnafu,
    popup::Popup,
    state::{State, Tab},
};
use crate::{
    model::{DeviceAction, Request},
    prompt::Fields,
    wireless::Worker,
};
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind,
};
use snafu::OptionExt;

pub(super) enum Effect {
    None,
    Quit,
    Refresh,
    Cancel,
    Run(Box<Request>),
}

pub(super) fn handle(
    state: &mut State,
    event: Event,
) -> Result<Effect, Error> {
    match event {
        Event::Key(key) if key.kind == KeyEventKind::Press => {
            _key(state, key)
        }
        Event::Paste(text) => {
            if let Some(fields) = _fields(state) {
                fields.paste(&text)?;
            }
            Ok(Effect::None)
        }
        _ => Ok(Effect::None),
    }
}

pub(super) fn dispatch(
    state: &mut State,
    effect: Dispatch<'_>,
) -> Result<bool, Error> {
    match effect.effect {
        Effect::Quit => return Ok(true),
        Effect::None => {}
        Effect::Refresh => effect.worker.refresh()?,
        Effect::Cancel => {
            effect.worker.cancel();
            state.busy = Some("Canceling");
            state.log("Canceling operation");
            state.cancelable = false;
        }
        Effect::Run(request) => {
            let label = request.label();
            let cancelable = request.cancelable();
            effect.worker.submit(*request)?;
            state.busy = Some(label);
            state.cancelable = cancelable;
            state.log(&format!("{label}..."));
        }
    }
    Ok(false)
}

pub(super) struct Dispatch<'a> {
    pub worker: &'a mut Worker,
    pub effect: Effect,
}

fn _key(state: &mut State, key: KeyEvent) -> Result<Effect, Error> {
    if tui::is_interrupt(key) {
        return Ok(Effect::Quit);
    }
    if key.code == KeyCode::Esc {
        return Ok(_escape(state));
    }
    if state.popup.is_some() {
        return _popup(state, key);
    }
    if matches!(key.code, KeyCode::Char('q')) {
        return Ok(Effect::Quit);
    }
    if let Some(effect) = _navigation(state, key.code) {
        return Ok(effect);
    }
    if state.busy.is_some()
        || (state.tab == Tab::Devices
            && key.code != KeyCode::Char('s'))
    {
        return Ok(Effect::None);
    }
    _operation(state, key.code)
}

fn _escape(state: &mut State) -> Effect {
    if let Some(popup) = state.popup.take() {
        return if matches!(popup, Popup::Auth { .. })
            && state.cancelable
        {
            Effect::Cancel
        } else {
            Effect::None
        };
    }
    if state.busy.is_some() {
        return if state.cancelable {
            Effect::Cancel
        } else {
            Effect::None
        };
    }
    if state.tab == Tab::Networks {
        return Effect::Quit;
    }
    state.tab = Tab::Networks;
    Effect::None
}

fn _navigation(state: &mut State, code: KeyCode) -> Option<Effect> {
    match code {
        KeyCode::Up | KeyCode::Char('k') => state.navigate(false),
        KeyCode::Down | KeyCode::Char('j') => state.navigate(true),
        KeyCode::Tab | KeyCode::Right => state.move_tab(true),
        KeyCode::BackTab | KeyCode::Left => state.move_tab(false),
        KeyCode::Char('a') => state.next_device(),
        _ => return None,
    }
    Some(Effect::None)
}

fn _operation(
    state: &mut State,
    code: KeyCode,
) -> Result<Effect, Error> {
    let action = match code {
        KeyCode::Enter => {
            return Ok(
                actions::enter(state)?.map_or(Effect::None, _run)
            );
        }
        KeyCode::Char('s') => return Ok(Effect::Refresh),
        KeyCode::Char('r') => DeviceAction::Scan,
        KeyCode::Char('d') => {
            return actions::disconnect(state).map(_run);
        }
        KeyCode::Char('p') => DeviceAction::Power(
            !state.device().context(NoInterfaceSnafu)?.powered,
        ),
        KeyCode::Char('f') => {
            actions::forget(state)?;
            return Ok(Effect::None);
        }
        KeyCode::Char('t') => {
            return actions::autoconnect(state).map(_run);
        }
        KeyCode::Char('c') => return actions::share(state).map(_run),
        _ => return _forms(state, code),
    };
    actions::device(state, action).map(_run)
}

fn _forms(state: &mut State, code: KeyCode) -> Result<Effect, Error> {
    if code == KeyCode::Char('h') {
        let device =
            state.device().context(NoInterfaceSnafu)?.clone();
        state.popup = Some(Popup::Hidden {
            fields: Fields::new(true, false),
            device,
        });
    }
    Ok(Effect::None)
}

fn _popup(state: &mut State, key: KeyEvent) -> Result<Effect, Error> {
    match state.popup.as_ref() {
        Some(Popup::Confirm { .. }) => match key.code {
            KeyCode::Char('n') => {
                state.popup = None;
                return Ok(Effect::None);
            }
            KeyCode::Char('y') | KeyCode::Enter => {}
            _ => return Ok(Effect::None),
        },
        Some(Popup::Qr(_)) => {
            if key.code == KeyCode::Enter {
                state.popup = None;
            }
            return Ok(Effect::None);
        }
        _ if key.code == KeyCode::Enter => {}
        _ => {
            if let Some(fields) = _fields(state) {
                fields.key(key);
            }
            return Ok(Effect::None);
        }
    }
    Ok(actions::submit(state)?.map_or(Effect::None, _run))
}

fn _fields(state: &mut State) -> Option<&mut Fields> {
    match state.popup.as_mut()? {
        Popup::Auth { fields, .. } | Popup::Hidden { fields, .. } => {
            Some(fields)
        }
        _ => None,
    }
}

fn _run(request: Request) -> Effect {
    Effect::Run(Box::new(request))
}
