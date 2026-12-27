use super::{
    error::{Error, NoCollisionSnafu},
    state::State,
};
use crate::transfer::{Choice, Operation};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use snafu::ensure;
use tui::Movement;

pub(super) fn handle(
    state: &mut State,
    key: KeyEvent,
) -> Result<bool, Error> {
    if state.task.is_some() {
        return Ok(false);
    }
    if tui::is_interrupt(key) {
        return Ok(true);
    }
    if state.help {
        if matches!(
            key.code,
            KeyCode::Esc
                | KeyCode::Enter
                | KeyCode::Right
                | KeyCode::Char('?')
        ) {
            state.help = false;
        }
        return Ok(false);
    }
    if state.review.is_some() {
        _review(state, key.code)?;
        return Ok(false);
    }
    if state.pane().is_some_and(|pane| pane.editing) {
        _query(state, key.code)?;
        return Ok(false);
    }
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => return Ok(true),
        KeyCode::Tab => {
            state.active = state
                .active
                .saturating_add(1)
                .checked_rem(state.panes.len())
                .unwrap_or(0);
        }
        _ => _browse(state, key.code)?,
    }
    Ok(false)
}

fn _browse(state: &mut State, key: KeyCode) -> Result<(), Error> {
    match (state.operation, key) {
        (_, KeyCode::Char(' ')) => state.mark(),
        (
            Operation::Remove,
            KeyCode::Delete | KeyCode::Char('d' | 'D'),
        ) => state.review()?,
        (operation, KeyCode::Char('a') | KeyCode::F(5))
            if operation != Operation::Remove =>
        {
            state.review()?;
        }
        (_, KeyCode::Char('?')) => state.help = true,
        _ => _navigate(state, key)?,
    }
    Ok(())
}

fn _navigate(state: &mut State, key: KeyCode) -> Result<(), Error> {
    let Some(pane) = state.pane_mut() else {
        return Ok(());
    };
    match key {
        KeyCode::Up | KeyCode::Char('k') => {
            pane.navigate(false);
        }
        KeyCode::Down | KeyCode::Char('j') => {
            pane.navigate(true);
        }
        KeyCode::Enter | KeyCode::Right => pane.enter()?,
        KeyCode::Backspace | KeyCode::Left => pane.parent()?,
        KeyCode::Char('/') => pane.search(),
        KeyCode::Char('r') => pane.reload()?,
        _ => {}
    }
    Ok(())
}

fn _query(state: &mut State, key: KeyCode) -> Result<(), Error> {
    let Some(pane) = state.pane_mut() else {
        return Ok(());
    };
    match key {
        KeyCode::Esc => pane.reload()?,
        KeyCode::Enter | KeyCode::Right => {
            pane.editing = false;
            pane.enter()?;
        }
        KeyCode::Up => {
            pane.navigate(false);
        }
        KeyCode::Down => {
            pane.navigate(true);
        }
        KeyCode::Backspace | KeyCode::Left => {
            pane.query.pop();
            pane.reparse();
        }
        KeyCode::Char(ch) => {
            pane.query.push(ch);
            pane.reparse();
        }
        _ => {}
    }
    Ok(())
}

fn _review(state: &mut State, key: KeyCode) -> Result<(), Error> {
    if matches!(key, KeyCode::Esc | KeyCode::Char('n' | 'N')) {
        state.review = None;
        return Ok(());
    }
    if matches!(key, KeyCode::Char('y' | 'Y')) {
        return state.apply();
    }
    let Some(review) = &mut state.review else {
        return Ok(());
    };
    match key {
        KeyCode::Up | KeyCode::Down | KeyCode::Char('k' | 'j') => {
            tui::navigate(
                &mut review.selection,
                Movement {
                    count: review.plan.entries.len(),
                    forward: matches!(
                        key,
                        KeyCode::Down | KeyCode::Char('j')
                    ),
                    wrap: true,
                },
            );
        }
        KeyCode::Char('s' | 'r') => {
            let Some(entry) = review
                .selection
                .selected()
                .and_then(|index| review.plan.entries.get_mut(index))
            else {
                return Ok(());
            };
            ensure!(entry.choice != Choice::Create, NoCollisionSnafu);
            entry.choice = if key == KeyCode::Char('s') {
                Choice::Skip
            } else {
                Choice::Replace
            };
        }
        _ => {}
    }
    Ok(())
}
