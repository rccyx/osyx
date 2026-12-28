use super::{popup, state::State};
use crate::otp::{Code, PERIOD};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Gauge, List, ListItem, Paragraph, Wrap},
};
use tui::{Highlight, Panel, Region, Scene, Theme};

const KEYS: &str = "↑↓ select  Enter unlock, then copy  l lock  / search\n\
    a add  e change secret  d remove  i initialize  ? help  q quit";

const NO_RECIPIENT: &str =
    "Select your own encryption key during initialization.";

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    let area = frame.area();
    if area.width < 70 || area.height < 20 {
        frame.render_widget(
            Paragraph::new("Enlarge terminal to 70 × 20. q: quit"),
            area,
        );
        return;
    }
    let [header, body, recipient, message, footer] =
        Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(8),
            Constraint::Length(3),
            Constraint::Length(2),
            Constraint::Length(3),
        ])
        .areas(area);
    frame.render_widget(_header(state, theme), header);
    _body(
        frame,
        Region {
            state: &mut *state,
            area: body,
            theme,
        },
    );
    frame.render_widget(_recipient(state, theme), recipient);
    frame.render_widget(
        Paragraph::new(state.message.as_str())
            .style(theme.message(state.error))
            .wrap(Wrap { trim: false }),
        message,
    );
    frame.render_widget(
        Paragraph::new(KEYS).wrap(Wrap { trim: false }),
        footer,
    );
    popup::draw(frame, Scene { state, theme });
}

fn _body(frame: &mut Frame<'_>, region: Region<&mut State>) {
    let Region { state, area, theme } = region;
    let [accounts, selected] = Layout::horizontal([
        Constraint::Percentage(38),
        Constraint::Percentage(62),
    ])
    .areas(area);
    _accounts(
        frame,
        Region {
            state: &mut *state,
            area: accounts,
            theme,
        },
    );
    let [code, countdown] =
        Layout::vertical([Constraint::Min(5), Constraint::Length(3)])
            .areas(selected);
    frame.render_widget(_code(state, theme), code);
    if let Some(code) = &state.code {
        frame.render_widget(_countdown(code, theme), countdown);
    }
}

fn _accounts(frame: &mut Frame<'_>, region: Region<&mut State>) {
    let Region { state, area, theme } = region;
    let rows: Vec<ListItem<'static>> = state
        .visible
        .iter()
        .map(|name| ListItem::new(name.to_string()))
        .collect();
    let title = if state.searching || !state.filter.is_empty() {
        format!(" Accounts / {} ", state.filter)
    } else {
        " Accounts ".into()
    };
    let block = theme.panel(Panel {
        title: &title,
        focused: true,
    });
    frame.render_stateful_widget(
        theme.select(Highlight {
            list: List::new(rows).block(block),
            focused: true,
        }),
        area,
        &mut state.selection,
    );
}

// the bar turns yellow then red as the code nears expiry
fn _countdown(code: &Code, theme: Theme) -> Gauge<'static> {
    let color = match code.remaining {
        0..=5 => Color::Red,
        6..=10 => Color::Yellow,
        _ => Color::Green,
    };
    let remaining = u16::try_from(code.remaining).unwrap_or(0);
    let period = u16::try_from(PERIOD).unwrap_or(u16::MAX);
    Gauge::default()
        .block(theme.panel(Panel {
            title: " Expires ",
            focused: false,
        }))
        .gauge_style(Style::default().fg(color))
        .ratio(f64::from(remaining) / f64::from(period))
        .label(format!("{}s", code.remaining))
}

fn _recipient(state: &State, theme: Theme) -> Paragraph<'_> {
    Paragraph::new(state.recipient.as_deref().unwrap_or(NO_RECIPIENT))
        .block(theme.panel(Panel {
            title: " GPG recipient · full fingerprint ",
            focused: false,
        }))
}

fn _code(state: &State, theme: Theme) -> Paragraph<'_> {
    let name = state
        .selected()
        .map_or("No account selected", gpg_store::Name::as_str);
    let mut lines =
        vec![Line::raw(""), Line::raw(name), Line::raw("")];
    if let Some(code) = &state.code {
        lines.push(Line::styled(
            code.digits.as_str(),
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ));
        lines.push(Line::raw(""));
        lines.push(Line::raw(
            "Enter or y copies the code · l locks it",
        ));
    } else if state.selected().is_some() {
        lines.push(Line::raw("Locked · Enter unlocks this account"));
    } else {
        lines.push(Line::raw("a: add an account"));
    }
    Paragraph::new(lines).alignment(Alignment::Center).block(
        theme.panel(Panel {
            title: " Selected account ",
            focused: false,
        }),
    )
}

fn _header(state: &State, theme: Theme) -> Paragraph<'static> {
    Paragraph::new(Line::from(vec![
        Span::styled(" TFA  ", theme.heading()),
        Span::raw(if state.recipient.is_some() {
            "GPG encrypted"
        } else {
            "Store not initialized · i: select GPG key"
        }),
        Span::raw(format!(" · {} accounts", state.visible.len())),
    ]))
}
