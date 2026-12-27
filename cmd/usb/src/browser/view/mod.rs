mod popup;

use super::{
    State,
    files::{Entry, Kind},
    pane::Pane,
    selection::Marked,
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{List, ListItem, Paragraph, Wrap},
};
use tui::{Highlight, Panel, Region, Scene, escape_control};

struct Column<'a> {
    index: usize,
    focused: bool,
    marks: Option<&'a Marked>,
    pane: &'a mut Pane,
}

pub fn draw(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    if frame.area().width < 50 || frame.area().height < 14 {
        frame.render_widget(
            Paragraph::new(
                "Enlarge terminal to at least 50 × 14. Esc returns.",
            ),
            frame.area(),
        );
        return;
    }
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(5),
        Constraint::Length(4),
    ])
    .areas(frame.area());
    _header(
        frame,
        Region {
            area: header,
            state,
            theme,
        },
    );
    _panes(
        frame,
        Region {
            area: body,
            state,
            theme,
        },
    );
    _footer(
        frame,
        Region {
            area: footer,
            state,
            theme,
        },
    );
    if state.popup.is_some() || state.task.is_some() {
        popup::draw(frame, Scene { state, theme });
    }
}

fn _header(frame: &mut Frame<'_>, region: Region<&mut State>) {
    let Region { area, state, theme } = region;
    let selected = state.marked_count();
    let status = if selected == 0 {
        String::new()
    } else {
        format!("  {selected} marked")
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" USB · Files ", theme.heading()),
            Span::styled(status, theme.muted_style()),
        ])),
        area,
    );
}

fn _panes(frame: &mut Frame<'_>, region: Region<&mut State>) {
    let Region { area, state, theme } = region;
    let areas: [Rect; 2] = Layout::horizontal([
        Constraint::Percentage(50),
        Constraint::Percentage(50),
    ])
    .areas(area);
    for (index, (pane, area)) in
        state.panes.iter_mut().zip(areas).enumerate()
    {
        let path = pane.path();
        let column = Column {
            index,
            focused: state.active == index,
            marks: state
                .marked
                .iter()
                .find(|marked| marked.path == path),
            pane,
        };
        _column(
            frame,
            Region {
                area,
                state: column,
                theme,
            },
        );
    }
}

fn _column(frame: &mut Frame<'_>, region: Region<Column<'_>>) {
    let Region { area, state, theme } = region;
    let Column {
        index,
        focused,
        marks,
        pane,
    } = state;
    let rows: Vec<_> = pane
        .rows
        .iter()
        .map(|row| _row(row, _is_marked(marks, row)))
        .collect();
    let title = format!(
        " {}{} · {} ",
        if index == 0 { "Local" } else { "USB" },
        if pane.readonly { " [read-only]" } else { "" },
        escape_control(&pane.path().display().to_string())
    );
    frame.render_stateful_widget(
        theme.select(Highlight {
            list: List::new(rows).block(theme.panel(Panel {
                title: &title,
                focused,
            })),
            focused,
        }),
        area,
        &mut pane.cursor,
    );
}

fn _footer(frame: &mut Frame<'_>, region: Region<&mut State>) {
    let Region { area, state, theme } = region;
    let message = if state.message.is_empty() {
        "Ready".into()
    } else {
        escape_control(&state.message)
    };
    let color = if state.error {
        theme.error
    } else {
        theme.muted
    };
    frame.render_widget(
        Paragraph::new(vec![
            Line::styled(message, Style::new().fg(color)),
            Line::raw(
                " ↑↓ navigate   Tab pane   Enter open   ← parent   \
                 Space mark",
            ),
            Line::raw(
                " c copy   m move   d delete   n folder   r rename",
            ),
            Line::raw(" x clear marks   Ctrl+r refresh   Esc back"),
        ])
        .wrap(Wrap { trim: false }),
        area,
    );
}

fn _is_marked(marks: Option<&Marked>, row: &Entry) -> bool {
    marks.is_some_and(|marked| {
        marked.names.entries().contains(&row.name)
    })
}

fn _row(row: &Entry, marked: bool) -> ListItem<'static> {
    ListItem::new(format!(
        "{} {}{}{}",
        if marked { "[✓]" } else { "[ ]" },
        escape_control(&row.name.to_string_lossy()),
        if row.kind == Kind::Directory { "/" } else { "" },
        if row.kind == Kind::Link { " @" } else { "" }
    ))
}
