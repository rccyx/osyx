use super::{Hit, state::State};
use crate::finger::{Digit, FINGERS, Finger, Hand};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
};
use std::time::Duration;
use tui::Theme;

struct Pad {
    glyph: Span<'static>,
    scanning: bool,
}

#[derive(Clone, Copy)]
pub(super) struct HandMap<'a> {
    pub area: Rect,
    pub state: &'a State,
    pub theme: Theme,
    pub elapsed: Duration,
}

#[derive(Clone, Copy)]
struct HandView<'a> {
    area: Rect,
    hand: Hand,
    state: &'a State,
    theme: Theme,
    elapsed: Duration,
}

struct FingerRow {
    area: Rect,
    lane: u16,
    finger: Finger,
    marker: Span<'static>,
}

struct FingerBranch {
    map: Rect,
    lane: u16,
    finger: Finger,
    marker: Pad,
    elapsed: Duration,
}

#[derive(Clone, Copy)]
struct FingerMarker<'a> {
    state: &'a State,
    finger: Finger,
    elapsed: Duration,
}

const PITCH: u16 = 7;

const WIDTH: u16 = 35;

const HEIGHT: u16 = 11;

const BUS_ROW: u16 = 7;

pub(super) fn draw(
    frame: &mut Frame<'_>,
    map: HandMap<'_>,
) -> Vec<Hit> {
    let HandMap {
        area,
        state,
        theme,
        elapsed,
    } = map;
    let [left, right] = Layout::horizontal([
        Constraint::Percentage(50),
        Constraint::Percentage(50),
    ])
    .areas(area);
    [(left, Hand::Left), (right, Hand::Right)]
        .into_iter()
        .flat_map(|(area, hand)| {
            _hand_view(
                frame,
                HandView {
                    area,
                    hand,
                    state,
                    theme,
                    elapsed,
                },
            )
        })
        .collect()
}

fn _hand_view(frame: &mut Frame<'_>, view: HandView<'_>) -> Vec<Hit> {
    let HandView {
        hand,
        state,
        elapsed,
        ..
    } = view;
    let inner = _panel(frame, view);
    let compact = inner.width < WIDTH || inner.height < HEIGHT;
    let map = if compact {
        inner
    } else {
        let map = inner.centered(
            Constraint::Length(WIDTH),
            Constraint::Length(HEIGHT),
        );
        _bus(frame, map);
        map
    };
    let fingers =
        FINGERS.into_iter().filter(|finger| finger.hand == hand);
    fingers
        .zip(0_u16..)
        .filter_map(|(finger, lane)| {
            let marker = _marker(FingerMarker {
                state,
                finger,
                elapsed,
            });
            let hit = if compact {
                _row(
                    frame,
                    FingerRow {
                        area: map,
                        lane,
                        finger,
                        marker: marker.glyph,
                    },
                )
            } else {
                _branch(
                    frame,
                    FingerBranch {
                        map,
                        lane,
                        finger,
                        marker,
                        elapsed,
                    },
                )
            };
            (!hit.is_empty()).then_some(Hit { rect: hit, finger })
        })
        .collect()
}

fn _panel(frame: &mut Frame<'_>, view: HandView<'_>) -> Rect {
    let HandView {
        area,
        hand,
        state,
        theme,
        ..
    } = view;
    let title = match hand {
        Hand::Left => " Left hand ",
        Hand::Right => " Right hand ",
    };
    let block = theme.panel(::tui::Panel {
        title,
        focused: state.finger().hand == hand,
    });
    let inner = block.inner(area);
    frame.render_widget(block, area);
    inner
}

fn _bus(frame: &mut Frame<'_>, map: Rect) {
    let style = Style::new().fg(Color::DarkGray);
    for (offset, line) in [
        (BUS_ROW, "└──────┴──────┼──────┴──────┘"),
        (8, "│"),
        (9, "╭─────┴─────╮"),
        (10, "╰───────────╯"),
    ] {
        let area =
            Rect::new(map.x, map.y.saturating_add(offset), WIDTH, 1);
        frame.render_widget(
            Line::styled(line, style).centered(),
            area,
        );
    }
}

fn _row(frame: &mut Frame<'_>, row: FingerRow) -> Rect {
    let FingerRow {
        area,
        lane,
        finger,
        marker,
    } = row;
    let hit =
        Rect::new(area.x, area.y.saturating_add(lane), area.width, 1)
            .intersection(area);
    if !hit.is_empty() {
        frame.render_widget(
            Line::from(vec![
                marker,
                Span::raw(format!("  {}", finger.digit.label())),
            ]),
            hit,
        );
    }
    hit
}

fn _branch(frame: &mut Frame<'_>, branch: FingerBranch) -> Rect {
    let FingerBranch {
        map,
        lane,
        finger,
        marker,
        elapsed,
    } = branch;
    let x = map.x.saturating_add(lane.saturating_mul(PITCH));
    let tip: u16 = match finger.digit {
        Digit::Middle => 1,
        Digit::Index | Digit::Ring => 2,
        Digit::Little => 3,
        Digit::Thumb => 4,
    };
    let label = Rect::new(
        x,
        map.y.saturating_add(tip.saturating_sub(1)),
        PITCH,
        1,
    );
    let terminal = Rect::new(x, map.y.saturating_add(tip), PITCH, 1);
    frame.render_widget(
        Line::styled(finger.digit.label(), marker.glyph.style)
            .centered(),
        label,
    );
    let color = marker.glyph.style.fg;
    frame
        .render_widget(Line::from(marker.glyph).centered(), terminal);
    let first = tip.saturating_add(1);
    let length = BUS_ROW.saturating_sub(first);
    let sweep = _tick(elapsed, length);
    for offset in first..BUS_ROW {
        let lit =
            marker.scanning && offset.saturating_sub(first) == sweep;
        let trace = if lit { "┃" } else { "│" };
        let color = match (lit, color) {
            (true, _) => Color::Yellow,
            (false, Some(Color::Green)) => Color::Green,
            _ => Color::DarkGray,
        };
        frame.render_widget(
            Line::styled(trace, Style::new().fg(color)).centered(),
            Rect::new(x, map.y.saturating_add(offset), PITCH, 1),
        );
    }
    Rect::new(
        x,
        label.y,
        PITCH,
        BUS_ROW.saturating_sub(tip).saturating_add(1),
    )
}

fn _tick(elapsed: Duration, count: u16) -> u16 {
    let frame = elapsed.as_millis() / 100;
    frame
        .checked_rem(u128::from(count))
        .and_then(|index| u16::try_from(index).ok())
        .unwrap_or_default()
}

fn _marker(marker: FingerMarker<'_>) -> Pad {
    let FingerMarker {
        state,
        finger,
        elapsed,
    } = marker;
    let active = state
        .progress
        .is_some_and(|progress| progress.finger == Some(finger));
    let (mut glyph, color) = if active {
        let frames = ["◐", "◓", "◑", "◒"];
        let frame = frames
            .get(usize::from(_tick(elapsed, 4)))
            .copied()
            .unwrap_or("◐");
        (frame, Color::Yellow)
    } else if state.queue.entries().contains(&finger) {
        ("◇", Color::Yellow)
    } else {
        match state.enrolled(finger) {
            Some(true) => ("●", Color::Green),
            Some(false) => ("○", Color::Gray),
            None => ("·", Color::DarkGray),
        }
    };
    let mut style = Style::new().fg(color);
    if finger == state.finger() {
        if !active && glyph == "○" {
            glyph = "◉";
        }
        style =
            style.add_modifier(Modifier::REVERSED | Modifier::BOLD);
    }
    Pad {
        glyph: Span::styled(glyph, style),
        scanning: active,
    }
}
