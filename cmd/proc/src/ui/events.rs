use super::{App, rows::Order};
use proc::Action;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind,
};

pub(super) fn handle(app: &mut App, event: Event) -> bool {
    match event {
        Event::Key(key)
            if key.kind == KeyEventKind::Press
                || key.kind == KeyEventKind::Repeat =>
        {
            if tui::is_interrupt(key) {
                return false;
            }
            if key.kind == KeyEventKind::Repeat
                && !app.searching
                && !matches!(
                    key.code,
                    KeyCode::Up
                        | KeyCode::Down
                        | KeyCode::PageUp
                        | KeyCode::PageDown
                )
            {
                return true;
            }
            _keypress(app, key)
        }
        Event::Paste(text) if app.searching => {
            tui::append_paste(&mut app.query, &text);
            app.refresh_rows();
            true
        }
        _ => true,
    }
}

fn _keypress(app: &mut App, key: KeyEvent) -> bool {
    if app.pending.is_some() {
        match key.code {
            KeyCode::Enter => app.confirm(),
            KeyCode::Esc => app.pending = None,
            _ => {}
        }
        return true;
    }
    if app.searching {
        _search(app, key.code);
        return true;
    }
    if let Some(action) = _action(key.code) {
        app.jump = None;
        app.request(action);
        return true;
    }
    if app.inspected.is_some() {
        return _detail(app, key.code);
    }
    _list(app, key.code)
}

const fn _action(key: KeyCode) -> Option<Action> {
    match key {
        KeyCode::Char('k') => Some(Action::Terminate),
        KeyCode::Char('K') => Some(Action::Kill),
        KeyCode::Char('p') => Some(Action::Pause),
        KeyCode::Char('r') => Some(Action::Resume),
        _ => None,
    }
}

fn _search(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Esc => {
            app.query.clone_from(&app.search_before);
            app.searching = false;
        }
        KeyCode::Enter => app.searching = false,
        KeyCode::Backspace => {
            app.query.pop();
        }
        KeyCode::Char(ch) if !ch.is_control() => app.query.push(ch),
        _ => return,
    }
    app.refresh_rows();
}

const fn _detail(app: &mut App, key: KeyCode) -> bool {
    match key {
        KeyCode::Esc => app.inspected = None,
        KeyCode::Char('q') => return false,
        KeyCode::Up => app.scroll = app.scroll.saturating_sub(1),
        KeyCode::Down => app.scroll = app.scroll.saturating_add(1),
        KeyCode::PageUp => app.scroll = app.scroll.saturating_sub(10),
        KeyCode::PageDown => {
            app.scroll = app.scroll.saturating_add(10);
        }
        _ => {}
    }
    true
}

fn _list(app: &mut App, key: KeyCode) -> bool {
    if let KeyCode::Char(ch) = key
        && let Some(digit) = ch.to_digit(10)
    {
        let digit = usize::try_from(digit).unwrap_or(0);
        app.jump = Some(
            app.jump
                .unwrap_or(0)
                .saturating_mul(10)
                .saturating_add(digit),
        );
        return true;
    }
    let prefix = app.jump.take();
    let count = isize::try_from(prefix.unwrap_or(1).max(1))
        .unwrap_or(isize::MAX);
    match key {
        KeyCode::Char('q') => return false,
        KeyCode::Up => _navigate(app, count.saturating_neg()),
        KeyCode::Down => _navigate(app, count),
        KeyCode::PageUp => _navigate(app, count.saturating_mul(-10)),
        KeyCode::PageDown => _navigate(app, count.saturating_mul(10)),
        KeyCode::Home => {
            app.cursor.select((!app.rows.is_empty()).then_some(0));
        }
        KeyCode::End => {
            app.cursor.select(app.rows.len().checked_sub(1));
        }
        KeyCode::Enter => {
            app.inspected = app.selected().map(|process| process.id);
            app.scroll = 0;
        }
        KeyCode::Char('/') => {
            app.search_before.clone_from(&app.query);
            app.searching = true;
        }
        // Esc first cancels a pending count, then clears the search
        KeyCode::Esc if prefix.is_some() => {}
        KeyCode::Esc => {
            app.query.clear();
            app.refresh_rows();
        }
        _ => _toggle(app, key),
    }
    true
}

fn _toggle(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Char('c') => app.sort(Order::Cpu),
        KeyCode::Char('m') => app.sort(Order::Memory),
        KeyCode::Char('t') => {
            app.tree = !app.tree;
            app.refresh_rows();
        }
        KeyCode::Char('u') => {
            app.own = !app.own;
            app.refresh_rows();
        }
        KeyCode::Char(' ') => {
            if let Some(id) = app.selected().map(|process| process.id)
                && !app.marks.remove(&id)
            {
                app.marks.insert(id);
            }
        }
        KeyCode::Char('x') => app.marks.clear(),
        _ => {}
    }
}

fn _navigate(app: &mut App, delta: isize) {
    let next = app.rows.len().checked_sub(1).map(|last| {
        app.cursor
            .selected()
            .unwrap_or(0)
            .saturating_add_signed(delta)
            .min(last)
    });
    app.cursor.select(next);
}
