use super::{_age, _bytes, _name, _percent, App};
use proc::{Details, Identity, Process};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::Style,
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};
use tui::{Scene, Theme, escape_control};

const KEYS: &str = "↑↓ scroll  k terminate  K force kill  p pause  \
    r resume\nEsc back  q quit";

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&mut App>) {
    let Scene { state: app, theme } = scene;
    let [header, body, notice, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(u16::from(!app.notice.is_empty())),
        Constraint::Length(2),
    ])
    .areas(frame.area());
    let Some(id) = app.inspected else { return };
    let title = app
        .snapshot
        .find(id)
        .map_or_else(|| format!("PID {}", id.pid), _name);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("proc · ", theme.heading()),
            Span::raw(title),
        ])),
        header,
    );
    let paragraph =
        Paragraph::new(_lines(app, theme)).wrap(Wrap { trim: false });
    // keep the scroll offset bounded to the rendered detail
    let count = paragraph.line_count(body.width);
    let max =
        u16::try_from(count.saturating_sub(usize::from(body.height)))
            .unwrap_or(u16::MAX);
    app.scroll = app.scroll.min(max);
    frame.render_widget(paragraph.scroll((app.scroll, 0)), body);
    frame.render_widget(
        Paragraph::new(escape_control(&app.notice))
            .style(theme.muted_style()),
        notice,
    );
    frame.render_widget(
        Paragraph::new(KEYS).style(theme.muted_style()),
        footer,
    );
}

fn _lines(app: &App, theme: Theme) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let process = app.inspected.and_then(|id| app.snapshot.find(id));
    if let Some(process) = process {
        lines.extend(_process(process));
        lines.extend(
            app.details.as_ref().map(_details).unwrap_or_default(),
        );
        lines.push(Line::raw(""));
        lines.extend(_children(app, theme));
    }
    if let Some(error) = &app.detail_error {
        lines.push(Line::styled(
            escape_control(error),
            Style::new().fg(theme.error),
        ));
    }
    lines
}

fn _process(process: &Process) -> [Line<'static>; 8] {
    [
        _field("PID", process.id.pid.to_string()),
        _field("Parent PID", process.parent.to_string()),
        _field("State", process.state_name()),
        _field("Uptime", _age(process.age)),
        _field("Threads", process.threads.to_string()),
        Line::raw(""),
        _field("CPU", _percent(process.cpu)),
        _field("Resident RAM", _bytes(process.rss)),
    ]
}

fn _details(details: &Details) -> Vec<Line<'static>> {
    let text = |value: &Option<String>| {
        value.as_deref().unwrap_or(super::NONE).to_owned()
    };
    vec![
        _field("Proportional RAM", _bytes(details.pss)),
        _field("Swap", _bytes(details.swap)),
        _field("Disk read", _rate(details.read_rate)),
        _field("Disk write", _rate(details.write_rate)),
        _field("Total read", _bytes(details.read)),
        _field("Total written", _bytes(details.written)),
        Line::raw(""),
        _field("User", text(&details.user)),
        _field("Executable", text(&details.executable)),
        _field("Directory", text(&details.directory)),
        _field("Command", text(&details.command)),
    ]
}

// a child must have started after the parent, or its PID was reused
fn _children(app: &App, theme: Theme) -> Vec<Line<'static>> {
    let Some(id) = app.inspected else {
        return Vec::new();
    };
    let mut children: Vec<_> = app
        .snapshot
        .processes
        .iter()
        .filter(|process| _child(process, id))
        .collect();
    if children.is_empty() {
        return Vec::new();
    }
    children.sort_unstable_by_key(|process| process.id.pid);
    let heading = Line::styled(
        format!("Child processes ({})", children.len()),
        theme.heading(),
    );
    let rows = children.into_iter().map(|process| {
        Line::raw(format!("  {}  {}", process.id.pid, _name(process)))
    });
    std::iter::once(heading).chain(rows).collect()
}

const fn _child(process: &Process, parent: Identity) -> bool {
    process.parent == parent.pid
        && process.id.start_ticks >= parent.start_ticks
}

fn _field(label: &str, value: impl AsRef<str>) -> Line<'static> {
    Line::raw(format!(
        "{label:18} {}",
        escape_control(value.as_ref())
    ))
}

fn _rate(value: Option<u64>) -> String {
    value.map_or_else(
        || super::NONE.into(),
        |value| format!("{}/s", _bytes(Some(value))),
    )
}
