use super::{Body, State};
use ratatui::{
    Frame,
    style::Style,
    text::Line,
    widgets::{List, ListItem, Paragraph, Wrap},
};
use tui::{Highlight, Panel, Region, escape_control};

const JOURNAL_KEYS: &str = " ↑↓ navigate  Enter inspect  p pause  \
    f filter  / search  e export  Tab switch  q quit";

pub fn screen(frame: &mut Frame<'_>, body: Body<'_>) {
    let Body {
        state,
        theme,
        panes,
    } = body;
    let following = if state.paused {
        "Paused"
    } else {
        "● Following"
    };
    let query = &state.query;
    frame.render_widget(
        Paragraph::new(format!(
            " Boot: {}   Priority: {}   Unit: {}\n {following}",
            query.boot.as_deref().unwrap_or("all"),
            query.priority.as_deref().unwrap_or("all"),
            query.unit.as_deref().unwrap_or("all"),
        )),
        panes.subtitle,
    );
    _journal(
        frame,
        Region {
            state,
            theme,
            area: panes.body,
        },
    );
    frame.render_widget(
        Paragraph::new(JOURNAL_KEYS).wrap(Wrap { trim: false }),
        panes.footer,
    );
}

fn _journal(frame: &mut Frame<'_>, region: Region<&mut State>) {
    let Region { state, theme, area } = region;
    let rows: Vec<_> = state
        .visible_logs()
        .into_iter()
        .map(|entry| {
            let color = match entry.priority.as_str() {
                "EMERG" | "ALERT" | "CRIT" | "ERROR" => theme.error,
                "WARN" => theme.warning,
                _ => theme.foreground,
            };
            ListItem::new(Line::styled(
                escape_control(&entry.line()),
                Style::new().fg(color),
            ))
        })
        .collect();
    frame.render_stateful_widget(
        theme.select(Highlight {
            list: List::new(rows).block(theme.panel(Panel {
                title: " Journal · UTC ",
                focused: true,
            })),
            focused: true,
        }),
        area,
        &mut state.log_list,
    );
}
