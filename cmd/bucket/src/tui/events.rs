use super::{
    Error, actions,
    error::{QueuedSnafu, QuitBusySnafu},
    state::{Input, Popup, Side, State},
    transfer,
    worker::{Outcome, Start, Task},
};
use crate::{remote::Deletion, transfer::Plan};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use snafu::ensure;

struct Review {
    _plan: Plan,
    _overwrite: bool,
    _key: KeyCode,
}

struct Confirm {
    _plan: Deletion,
    _value: String,
    _key: KeyCode,
}

struct Entry {
    _kind: Input,
    _value: String,
    _key: KeyCode,
}

const HELP: &str = "\
Tab         Switch pane
↑↓ / j k    Navigate
Enter / →   Open directory or object details
Backspace   Parent directory
Space       Mark/unmark
u / d       Review upload / download selected entries or buckets
D           Download the entire open bucket
Delete      Review remote deletion (bucket at root)
m           Create remote folder
B           Create private bucket
i           Details / bucket access settings
/           Filter current listing (empty clears)
g           Edit location, an empty remote location lists buckets
r           Refresh
n           Fetch next remote page
x           Cancel transfer queue
q / Ctrl+C  Quit, active transfers are cancelled first
Esc         Close popup or quit

Review: o overwrites existing files, s skips them.
Deletion requires typing the displayed confirmation exactly.";

pub(super) fn handle(
    state: &mut State,
    key: KeyEvent,
) -> Result<bool, Error> {
    if tui::is_interrupt(key) {
        return _quit(state);
    }
    if state.popup.is_some() {
        _popup(state, key.code)?;
        return Ok(false);
    }
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => return _quit(state),
        KeyCode::Tab | KeyCode::BackTab => {
            state.active = state.active.other();
        }
        KeyCode::Down | KeyCode::Char('j') => _down(state),
        KeyCode::Up | KeyCode::Char('k') => {
            state.pane_mut().navigate(false);
        }
        KeyCode::Char(' ') => state.pane_mut().mark(),
        KeyCode::Char('?') => {
            state.popup = Some(Popup::Text(HELP.into()));
        }
        KeyCode::Char('e') => {
            state.popup = Some(Popup::Text(state.message.clone()));
        }
        KeyCode::Char('x') => _cancel(state),
        _ => _action(state, key.code)?,
    }
    if state.popup.is_some() {
        state.scroll = 0;
    }
    Ok(false)
}

fn _action(state: &mut State, key: KeyCode) -> Result<(), Error> {
    match key {
        KeyCode::Enter | KeyCode::Right => actions::enter(state)?,
        KeyCode::Backspace | KeyCode::Left => actions::parent(state)?,
        KeyCode::Char('u') => transfer::upload(state)?,
        KeyCode::Char('d') => transfer::download(state)?,
        KeyCode::Char('D') => transfer::bucket(state)?,
        KeyCode::Delete => actions::delete(state)?,
        KeyCode::Char('i') => actions::details(state)?,
        KeyCode::Char('/') => actions::input(state, Input::Filter),
        KeyCode::Char('g') => actions::input(state, Input::Location),
        KeyCode::Char('m') => actions::input(state, Input::Folder),
        KeyCode::Char('B') => actions::input(state, Input::Bucket),
        KeyCode::Char('r') if state.active == Side::Local => {
            state.local(&state.root.clone())?;
        }
        KeyCode::Char('r') => state.load(false),
        KeyCode::Char('n')
            if state.next.is_some() && state.listing.is_none() =>
        {
            state.load(true);
        }
        _ => {}
    }
    Ok(())
}

// reaching the last loaded remote row pulls in the next page
fn _down(state: &mut State) {
    state.pane_mut().navigate(true);
    let last =
        state.pane().selection.selected().is_some_and(|index| {
            index.saturating_add(1) >= state.pane().visible().count()
        });
    if state.active == Side::Remote
        && state.listing.is_none()
        && state.next.is_some()
        && last
    {
        state.load(true);
    }
}

fn _cancel(state: &mut State) {
    if let Some(task) = &state.task {
        task.cancel.stop();
        state.message = "Cancelling transfer…".into();
    }
}

// a running transfer is cancelled and cleaned up before the app exits
fn _quit(state: &mut State) -> Result<bool, Error> {
    if let Some(task) = &state.task {
        task.cancel.stop();
        state.quitting = true;
        state.message =
            "Cancelling transfer and cleaning up before exit…".into();
        return Ok(false);
    }
    ensure!(!state.busy(), QuitBusySnafu);
    Ok(true)
}

fn _popup(state: &mut State, key: KeyCode) -> Result<(), Error> {
    if _scroll(state, key) {
        return Ok(());
    }
    let Some(popup) = state.popup.take() else {
        return Ok(());
    };
    if key == KeyCode::Esc {
        return Ok(());
    }
    state.popup = match popup {
        Popup::Text(_)
            if matches!(key, KeyCode::Enter | KeyCode::Char('q')) =>
        {
            None
        }
        popup @ Popup::Text(_) => Some(popup),
        Popup::Review { plan, overwrite } => _review(
            state,
            Review {
                _plan: plan,
                _overwrite: overwrite,
                _key: key,
            },
        )?,
        Popup::Delete { plan, value } => _confirm(
            state,
            Confirm {
                _plan: plan,
                _value: value,
                _key: key,
            },
        )?,
        Popup::Input { kind, value } => _entry(
            state,
            Entry {
                _kind: kind,
                _value: value,
                _key: key,
            },
        )?,
    };
    Ok(())
}

const fn _scroll(state: &mut State, key: KeyCode) -> bool {
    match key {
        KeyCode::PageDown => {
            state.scroll = state.scroll.saturating_add(8);
        }
        KeyCode::PageUp => {
            state.scroll = state.scroll.saturating_sub(8);
        }
        KeyCode::Home => state.scroll = 0,
        _ => return false,
    }
    true
}

fn _review(
    state: &mut State,
    review: Review,
) -> Result<Option<Popup>, Error> {
    let Review {
        _plan: plan,
        _overwrite: mut overwrite,
        _key: key,
    } = review;
    match key {
        KeyCode::Char('o') => overwrite = true,
        KeyCode::Char('s') => overwrite = false,
        KeyCode::Enter => {
            ensure!(state.task.is_none(), QueuedSnafu);
            let start = Start { plan, overwrite };
            state.task =
                Some(Task::start(state.remote.clone(), start));
            state.finished = None;
            return Ok(None);
        }
        _ => {}
    }
    Ok(Some(Popup::Review { plan, overwrite }))
}

fn _confirm(
    state: &mut State,
    confirm: Confirm,
) -> Result<Option<Popup>, Error> {
    let Confirm {
        _plan: plan,
        _value: mut value,
        _key: key,
    } = confirm;
    if key != KeyCode::Enter {
        _edit(&mut value, key);
        return Ok(Some(Popup::Delete { plan, value }));
    }
    if value != plan.confirmation {
        state.fail(
            "Confirmation doesn't match, nothing deleted".into(),
        );
        return Ok(Some(Popup::Delete { plan, value }));
    }
    let remote = state.remote.clone();
    state.start(async move {
        remote.delete(&plan).await?;
        Ok(Outcome::Message("Deletion complete".into()))
    })?;
    Ok(None)
}

fn _entry(
    state: &mut State,
    entry: Entry,
) -> Result<Option<Popup>, Error> {
    let Entry {
        _kind: kind,
        _value: mut value,
        _key: key,
    } = entry;
    if key == KeyCode::Enter {
        actions::submit(state, actions::Form { kind, value })?;
        return Ok(None);
    }
    _edit(&mut value, key);
    Ok(Some(Popup::Input { kind, value }))
}

fn _edit(value: &mut String, key: KeyCode) {
    match key {
        KeyCode::Char(ch) if !ch.is_control() => value.push(ch),
        KeyCode::Backspace => {
            value.pop();
        }
        _ => {}
    }
}
