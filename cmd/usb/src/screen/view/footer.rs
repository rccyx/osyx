use super::super::state::{State, Tab};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    widgets::{Paragraph, Wrap},
};
use tui::{Panel, Region, escape_control};

const STORAGE_KEYS: &str = " ↑↓ navigate  Tab switch  Enter actions  \
    b browse  m mount  u unmount  e eject  f flash  / search  q quit";
const DEVICE_KEYS: &str =
    " ↑↓ navigate  Tab switch  t list/tree  / search  q quit";

const KEYS: u16 = 2;
const BORDERS: u16 = 2;
const MESSAGE: u16 = 4;

// a long message gets more lines instead of being cut off
pub fn height(state: &State, width: u16) -> u16 {
    let inside = usize::from(width.saturating_sub(BORDERS)).max(1);
    // words wrap early, so a line never fills up completely
    let lines = state
        .message
        .chars()
        .count()
        .div_ceil(inside.saturating_sub(inside / 8).max(1));
    u16::try_from(lines)
        .unwrap_or(MESSAGE)
        .clamp(1, MESSAGE)
        .saturating_add(KEYS)
        .saturating_add(BORDERS)
}

pub fn draw(frame: &mut Frame<'_>, region: &Region<&State>) {
    let &Region { area, state, theme } = region;
    let [activity, keys] = Layout::vertical([
        Constraint::Min(3),
        Constraint::Length(KEYS),
    ])
    .areas(area);
    frame.render_widget(
        Paragraph::new(escape_control(&state.message))
            .wrap(Wrap { trim: false })
            .block(theme.panel(Panel {
                title: " Activity ",
                focused: false,
            })),
        activity,
    );
    let help = if state.tab == Tab::Storage {
        STORAGE_KEYS
    } else {
        DEVICE_KEYS
    };
    frame.render_widget(
        Paragraph::new(help).wrap(Wrap { trim: false }),
        keys,
    );
}
