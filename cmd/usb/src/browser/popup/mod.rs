mod batch;

use super::{
    Error, State,
    error::{OneEntrySnafu, RefreshSnafu},
    files::{self, Rename, RenameTo},
};
use ratatui::{
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    widgets::ListState,
};
use snafu::IntoError;
use std::ffi::OsStr;

pub use batch::{
    DeleteGroup, DeleteReview, Destination, Review, TransferRow,
};

pub enum Popup {
    Destination(Destination),
    Transfer(Review),
    Delete(DeleteReview),
    Name(NameForm),
}

pub struct NameForm {
    pub mode: NameMode,
    pub value: String,
}

pub enum NameMode {
    Folder,
    Rename(Rename),
}

#[derive(Clone, Copy)]
struct Navigation {
    key: KeyCode,
    count: usize,
}

pub fn transfer(
    state: &mut State,
    moving: bool,
) -> Result<(), Error> {
    state.sources()?;
    state.error = false;
    state.popup = Some(Popup::Destination(Destination {
        cursor: ListState::default()
            .with_selected(Some(state.default_target())),
        moving,
    }));
    Ok(())
}

pub fn delete(state: &mut State) -> Result<(), Error> {
    let review = batch::delete_review(state)?;
    state.error = false;
    state.popup = Some(Popup::Delete(review));
    Ok(())
}

pub fn name(state: &mut State) -> Result<(), Error> {
    let pane = state.pane()?;
    pane.check()?;
    files::writable(&pane.dir)?;
    state.error = false;
    state.popup = Some(Popup::Name(NameForm {
        mode: NameMode::Folder,
        value: String::new(),
    }));
    Ok(())
}

pub fn rename(state: &mut State) -> Result<(), Error> {
    let pane = state.pane()?;
    pane.check()?;
    let picks = state.picks()?;
    let [name] = <[_; 1]>::try_from(picks)
        .map_err(|_| OneEntrySnafu.build())?;
    let value = name.to_string_lossy().into_owned();
    let source = files::plan_rename(&pane.dir, name)?;
    state.error = false;
    state.popup = Some(Popup::Name(NameForm {
        mode: NameMode::Rename(source),
        value,
    }));
    Ok(())
}

pub fn key(state: &mut State, key: KeyEvent) -> Result<bool, Error> {
    let Some(mut popup) = state.popup.take() else {
        return Ok(false);
    };
    if key.code == KeyCode::Esc {
        return Ok(false);
    }
    let action = if key.code == KeyCode::Enter {
        _commit(state, &popup).map(|()| true)
    } else {
        _edit(&mut popup, key).map(|()| false)
    };
    if !matches!(action, Ok(true)) {
        state.popup = Some(popup);
    }
    action.map(|_| false)
}

impl NameMode {
    pub const fn title(&self) -> &'static str {
        match self {
            Self::Folder => " New folder ",
            Self::Rename(_) => " Rename ",
        }
    }
}

fn _commit(state: &mut State, popup: &Popup) -> Result<(), Error> {
    match popup {
        Popup::Destination(destination) => {
            let review = batch::transfer_review(state, destination)?;
            state.error = false;
            state.popup = Some(Popup::Transfer(review));
            Ok(())
        }
        Popup::Transfer(review) => {
            batch::start_transfer(state, review)
        }
        Popup::Delete(review) => batch::start_delete(state, review),
        Popup::Name(form) => _apply_name(state, form),
    }
}

fn _apply_name(
    state: &mut State,
    form: &NameForm,
) -> Result<(), Error> {
    let pane = state.pane()?;
    pane.check()?;
    let new_name = OsStr::new(&form.value);
    match &form.mode {
        NameMode::Folder => {
            files::create_folder(&pane.dir, new_name)?;
            state.message = format!("Created {}", form.value);
        }
        NameMode::Rename(source) => {
            let to = RenameTo {
                source,
                name: new_name,
            };
            files::rename(&pane.dir, to)?;
            state.clear_renamed_marks(&source.name)?;
            state.message = format!("Renamed to {}", form.value);
        }
    }
    state.error = false;
    if let Err(error) = state.refresh() {
        state.report_error(&RefreshSnafu.into_error(error));
    } else if let Some(pane) = state.panes.get_mut(state.active) {
        pane.select(Some(new_name));
    }
    Ok(())
}

fn _edit(popup: &mut Popup, key: KeyEvent) -> Result<(), Error> {
    match popup {
        Popup::Destination(destination) => {
            let key = match key.code {
                KeyCode::Tab | KeyCode::Right => KeyCode::Down,
                KeyCode::BackTab | KeyCode::Left => KeyCode::Up,
                other => other,
            };
            _navigate(
                &mut destination.cursor,
                Navigation { key, count: 2 },
            );
            Ok(())
        }
        Popup::Transfer(review) => {
            let count = review.entries.len();
            _navigate(
                &mut review.cursor,
                Navigation {
                    key: key.code,
                    count,
                },
            );
            review.edit(key.code)
        }
        Popup::Delete(review) => {
            let count = review.count();
            _navigate(
                &mut review.cursor,
                Navigation {
                    key: key.code,
                    count,
                },
            );
            Ok(())
        }
        Popup::Name(form) => {
            _type(&mut form.value, key);
            Ok(())
        }
    }
}

fn _type(value: &mut String, key: KeyEvent) {
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    let plain = !key
        .modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
    match key.code {
        KeyCode::Char('u') if control => value.clear(),
        KeyCode::Char(ch) if plain && !ch.is_control() => {
            value.push(ch);
        }
        KeyCode::Backspace => {
            value.pop();
        }
        _ => (),
    }
}

fn _navigate(cursor: &mut ListState, navigation: Navigation) {
    if !matches!(
        navigation.key,
        KeyCode::Up | KeyCode::Down | KeyCode::Char('j' | 'k')
    ) {
        return;
    }
    tui::navigate(
        cursor,
        tui::Movement {
            count: navigation.count,
            forward: matches!(
                navigation.key,
                KeyCode::Down | KeyCode::Char('j')
            ),
            wrap: true,
        },
    );
}
