use super::{_bytes, _percent};
use crate::ui::{App, rows::Order};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{HighlightSpacing, Paragraph, Row, Table, TableState},
};
use tui::{Region, Scene, Theme, escape_control};

struct Meter {
    name: &'static str,
    value: Option<u64>,
    detail: String,
    theme: Theme,
}

const KEYS: &str = "↑↓/N↑↓ move  Enter inspect  / search  c CPU  \
    m RAM  t tree  u mine/all\n\
    Space mark  x clear  k terminate  K kill  p pause  r resume  q quit";
const BAR: usize = 12;
const WIDTHS: [Constraint; 5] = [
    Constraint::Length(1),
    Constraint::Length(8),
    Constraint::Min(8),
    Constraint::Length(8),
    Constraint::Length(12),
];

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&mut App>) {
    let Scene { state: app, theme } = scene;
    let [header, search, body, summary, notice, footer] =
        Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(2),
            Constraint::Length(u16::from(!app.notice.is_empty())),
            Constraint::Length(2),
        ])
        .areas(frame.area());
    let muted = theme.muted_style();
    frame.render_widget(_header(app, theme), header);
    frame.render_widget(_search(app, theme), search);
    _table(
        frame,
        Region {
            area: body,
            state: app,
            theme,
        },
    );
    frame.render_widget(
        Paragraph::new(_resources(app, theme)),
        summary,
    );
    frame.render_widget(
        Paragraph::new(escape_control(&app.notice)).style(muted),
        notice,
    );
    frame.render_widget(Paragraph::new(KEYS).style(muted), footer);
}

fn _header(app: &App, theme: Theme) -> Paragraph<'static> {
    let processes = &app.snapshot.processes;
    let running = processes.iter().filter(|p| p.state == 'R').count();
    let filtered = app.rows.len() != processes.len();
    let shown = if filtered || !app.marks.is_empty() {
        format!(
            " · {} shown · {} marked",
            app.rows.len(),
            app.marks.len()
        )
    } else {
        String::new()
    };
    let hidden = match app.snapshot.inaccessible {
        0 => String::new(),
        count => format!(" · {count} unreadable/exited"),
    };
    Paragraph::new(Line::from(vec![
        Span::styled("proc  ", theme.heading()),
        Span::raw(format!(
            "{} processes · {running} running",
            processes.len()
        )),
        Span::styled(shown, theme.muted_style()),
        Span::styled(hidden, theme.muted_style()),
    ]))
}

fn _search(app: &App, theme: Theme) -> Paragraph<'static> {
    let mode = if app.own { "Mine" } else { "All" };
    let tree = if app.tree && app.query.is_empty() {
        "Tree"
    } else {
        "List"
    };
    let order = match app.order {
        Order::Cpu => "CPU",
        Order::Memory => "RAM",
    };
    let query = if app.searching {
        format!("/ {}▏", escape_control(&app.query))
    } else if app.query.is_empty() {
        "/ search".into()
    } else {
        format!("/ {}", escape_control(&app.query))
    };
    let jump = app
        .jump
        .map_or_else(String::new, |count| format!(" · jump {count}"));
    Paragraph::new(Line::from(vec![
        Span::styled(
            format!("{mode} · {tree} · {order}↓{jump}  "),
            theme.muted_style(),
        ),
        Span::raw(query),
    ]))
}

// the table renders only the visible slice, so the cursor is
// rebased onto it
fn _table(frame: &mut Frame<'_>, region: Region<&mut App>) {
    let Region {
        area,
        state: app,
        theme,
    } = region;
    let capacity = usize::from(area.height.saturating_sub(1));
    let offset = _offset(app, capacity);
    *app.cursor.offset_mut() = offset;
    let mut cursor = TableState::default().with_selected(
        app.cursor
            .selected()
            .map(|selected| selected.saturating_sub(offset)),
    );
    let rows = app
        .rows
        .iter()
        .skip(offset)
        .take(capacity)
        .filter_map(|row| _row(app, *row));
    let (cpu, rss) = match app.order {
        Order::Cpu => ("CPU ↓", "RSS"),
        Order::Memory => ("CPU", "RSS ↓"),
    };
    let header = Row::new(["", "PID", "Process", cpu, rss])
        .style(theme.heading());
    let widget = Table::new(rows, WIDTHS)
        .header(header)
        .highlight_symbol(Span::styled("› ", theme.heading()))
        .highlight_spacing(HighlightSpacing::Always)
        .row_highlight_style(
            Style::new().add_modifier(Modifier::BOLD),
        );
    frame.render_stateful_widget(widget, area, &mut cursor);
}

fn _row(
    app: &App,
    row: crate::ui::rows::Row,
) -> Option<Row<'static>> {
    let process = app.snapshot.processes.get(row.index)?;
    let marked = if app.marks.contains(&process.id) {
        "✓"
    } else {
        " "
    };
    let indent = "  ".repeat(row.depth.min(8));
    let branch = if row.depth > 0 { "└ " } else { "" };
    Some(Row::new([
        marked.to_owned(),
        process.id.pid.to_string(),
        format!("{indent}{branch}{}", escape_control(&process.name)),
        _percent(process.cpu),
        _bytes(process.rss),
    ]))
}

// keeps the selection on screen while moving the window as little
// as possible
fn _offset(app: &App, capacity: usize) -> usize {
    let offset = app
        .cursor
        .offset()
        .min(app.rows.len().saturating_sub(capacity));
    let selected = app.cursor.selected().unwrap_or(0);
    let last = offset.saturating_add(capacity.saturating_sub(1));
    if selected < offset {
        selected
    } else if selected > last {
        selected.saturating_sub(capacity.saturating_sub(1))
    } else {
        offset
    }
}

fn _resources(app: &App, theme: Theme) -> Vec<Line<'static>> {
    let snapshot = &app.snapshot;
    let cpu = snapshot.cpu;
    let used = snapshot.memory_used();
    let total = snapshot.memory_total;
    let idle = cpu.map(|value| 10_000_u64.saturating_sub(value));
    let ram = u128::from(used)
        .saturating_mul(10_000)
        .checked_div(u128::from(total))
        .and_then(|value| u64::try_from(value).ok());
    let cpu = Meter {
        name: "CPU",
        value: cpu,
        detail: format!(
            "{} used · {} idle/wait",
            _percent(cpu),
            _percent(idle)
        ),
        theme,
    };
    let ram = Meter {
        name: "RAM",
        value: ram,
        detail: format!(
            "{} / {} · {} available",
            _bytes(Some(used)),
            _bytes(Some(total)),
            _bytes(Some(snapshot.memory_available))
        ),
        theme,
    };
    vec![_meter(cpu), _meter(ram)]
}

fn _meter(meter: Meter) -> Line<'static> {
    let Meter {
        name,
        value,
        detail,
        theme,
    } = meter;
    let filled = value
        .unwrap_or(0)
        .saturating_mul(12)
        .checked_div(10_000)
        .unwrap_or(0)
        .min(12);
    let count = usize::try_from(filled).unwrap_or(0);
    Line::from(vec![
        Span::styled(format!("{name}  "), theme.heading()),
        Span::styled(
            "█".repeat(count),
            Style::new().fg(theme.accent),
        ),
        Span::styled(
            "░".repeat(BAR.saturating_sub(count)),
            theme.muted_style(),
        ),
        Span::raw(format!("  {detail}")),
    ])
}
