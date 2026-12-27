use super::{
    Error, readout,
    state::{Popup, State},
};
use crate::filesystem::Mount;
use ratatui::{
    crossterm::event::{KeyCode, KeyEvent},
    widgets::ListState,
};
use std::path::Path;

pub enum Effect {
    Continue,
    Quit,
    Authorize,
}

struct Typing {
    _value: String,
    _key: KeyCode,
}

struct Picking {
    _rows: Vec<Mount>,
    _selection: ListState,
    _key: KeyCode,
}

struct Paging {
    _text: String,
    _key: KeyCode,
}

const HELP: &str = "\
↑↓ / j k       Select
Enter / →      Open directory or locate a result
Backspace / ←  Parent directory
Tab            Switch browser/details focus
/              Search paths under this directory
l              Toggle the largest files under this directory
a              Toggle allocated/apparent sizes
m              Select a mounted filesystem
g              Open a directory by path
r              Rescan current directory and refresh health
x              Cancel scan, keep partial results
h              Authorize read-only SMART access with sudo
i              Full drive and SMART details
[ / ]          Select backing drive when several exist
e              Recent errors and unreadable paths
q / Ctrl+C     Quit

Scanning stays within one mount and never follows symlinks.
Allocated sizes deduplicate hard-linked file storage.
Shared blocks, compression and snapshots can affect totals.
Search indexes what the scan has found when you press /.
All operations are read-only. SMART readings depend on hardware.";

pub fn handle(
    state: &mut State,
    key: KeyEvent,
) -> Result<Effect, Error> {
    if tui::is_interrupt(key) {
        return Ok(Effect::Quit);
    }
    if state.popup.is_some() {
        _popup(state, key.code)?;
        return Ok(Effect::Continue);
    }
    if state.browser.editing {
        _search(state, key.code);
        return Ok(Effect::Continue);
    }
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => return Ok(Effect::Quit),
        KeyCode::Char('h') => return Ok(Effect::Authorize),
        KeyCode::Tab => state.details = !state.details,
        KeyCode::Down | KeyCode::Char('j') => _step(state, true),
        KeyCode::Up | KeyCode::Char('k') => _step(state, false),
        _ => _browse(state, key.code)?,
    }
    Ok(Effect::Continue)
}

fn _step(state: &mut State, forward: bool) {
    if !state.details {
        state.browser.navigate(forward);
    } else if forward {
        state.scroll = state.scroll.saturating_add(1);
    } else {
        state.scroll = state.scroll.saturating_sub(1);
    }
}

fn _browse(state: &mut State, key: KeyCode) -> Result<(), Error> {
    match key {
        KeyCode::Right | KeyCode::Enter => {
            if let Some(path) = state.browser.enter() {
                state.open(&path)?;
            }
            state.scroll = 0;
        }
        KeyCode::Left | KeyCode::Backspace => {
            if let Some(path) = state.browser.parent() {
                state.open(&path)?;
            }
            state.scroll = 0;
        }
        KeyCode::Char('/') => state.browser.search(),
        KeyCode::Char('l') => state.browser.rank(),
        KeyCode::Char('a') => {
            state.browser.apparent = !state.browser.apparent;
            state.browser.rebuild();
        }
        KeyCode::Char('r') => {
            let root = state.browser.path(state.browser.current);
            state.open(&root)?;
        }
        KeyCode::Char('x') => state.cancel(),
        _ => _details(state, key),
    }
    Ok(())
}

fn _details(state: &mut State, key: KeyCode) {
    match key {
        KeyCode::Char('m') => state.mounts(),
        KeyCode::Char('g') => {
            let path = state.browser.path(state.browser.current);
            state.popup = Some(Popup::Location(
                path.to_string_lossy().into_owned(),
            ));
        }
        KeyCode::Char('e') => {
            state.scroll = 0;
            let log: Vec<_> =
                state.errors.iter().rev().cloned().collect();
            state.popup = Some(Popup::Text(log.join("\n")));
        }
        KeyCode::Char('i') => {
            state.popup = Some(Popup::Text(readout::drive(state)));
        }
        KeyCode::Char('?') => {
            state.popup = Some(Popup::Text(HELP.into()));
        }
        KeyCode::Char(']') => {
            let count = state
                .observation
                .as_ref()
                .map_or(0, |observation| observation.health.len());
            state.device = state
                .device
                .saturating_add(1)
                .checked_rem(count)
                .unwrap_or(0);
        }
        KeyCode::Char('[') => {
            state.device = state.device.saturating_sub(1);
        }
        _ => {}
    }
}

fn _search(state: &mut State, key: KeyCode) {
    match key {
        KeyCode::Esc => state.browser.clear(),
        KeyCode::Enter => state.browser.editing = false,
        KeyCode::Backspace => {
            state.browser.query.pop();
            state.browser.refine();
        }
        KeyCode::Char(ch) if !ch.is_control() => {
            state.browser.query.push(ch);
            state.browser.refine();
        }
        _ => {}
    }
}

// each handler hands the popup back when it stays open
fn _popup(state: &mut State, key: KeyCode) -> Result<(), Error> {
    let Some(popup) = state.popup.take() else {
        return Ok(());
    };
    if key == KeyCode::Esc {
        state.scroll = 0;
        return Ok(());
    }
    state.popup = match popup {
        Popup::Location(value) => _location(
            state,
            Typing {
                _value: value,
                _key: key,
            },
        )?,
        Popup::Mounts { rows, selection } => _mounts(
            state,
            Picking {
                _rows: rows,
                _selection: selection,
                _key: key,
            },
        )?,
        Popup::Text(text) => _page(
            state,
            Paging {
                _text: text,
                _key: key,
            },
        ),
    };
    Ok(())
}

fn _location(
    state: &mut State,
    typing: Typing,
) -> Result<Option<Popup>, Error> {
    let Typing {
        _value: mut value,
        _key: key,
    } = typing;
    match key {
        KeyCode::Enter => {
            state.open(Path::new(&value))?;
            return Ok(None);
        }
        KeyCode::Backspace => {
            value.pop();
        }
        KeyCode::Char(ch) if !ch.is_control() => value.push(ch),
        _ => {}
    }
    Ok(Some(Popup::Location(value)))
}

fn _mounts(
    state: &mut State,
    picking: Picking,
) -> Result<Option<Popup>, Error> {
    let Picking {
        _rows: rows,
        _selection: mut selection,
        _key: key,
    } = picking;
    let current = selection.selected().unwrap_or(0);
    match key {
        KeyCode::Down | KeyCode::Char('j') => {
            let last = rows.len().saturating_sub(1);
            selection
                .select(Some(current.saturating_add(1).min(last)));
        }
        KeyCode::Up | KeyCode::Char('k') => {
            selection.select(Some(current.saturating_sub(1)));
        }
        KeyCode::Enter => {
            if let Some(row) = rows.get(current) {
                state.open(&row.target)?;
            }
            return Ok(None);
        }
        _ => {}
    }
    Ok(Some(Popup::Mounts { rows, selection }))
}

fn _page(state: &mut State, paging: Paging) -> Option<Popup> {
    let Paging {
        _text: text,
        _key: key,
    } = paging;
    match key {
        KeyCode::Enter | KeyCode::Char('q') => {
            state.scroll = 0;
            return None;
        }
        KeyCode::Down | KeyCode::PageDown => {
            state.scroll = state.scroll.saturating_add(5);
        }
        KeyCode::Up | KeyCode::PageUp => {
            state.scroll = state.scroll.saturating_sub(5);
        }
        _ => {}
    }
    Some(Popup::Text(text))
}
