use super::{Body, State};
use crate::model::{Kind, Unit, bytes, duration};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::Style,
    text::{Line, Span},
    widgets::{List, ListItem, Paragraph, Wrap},
};
use tui::{Highlight, Panel, Region, Theme, escape_control};

#[derive(Clone, Copy)]
struct RowStyle {
    kind: Kind,
    width: usize,
    theme: Theme,
}

const UNIT_KEYS: &str = " ↑↓ navigate  Tab switch  Enter actions  \
    a start  s stop  r restart  l logs\n \
    e enable  d disable  t type  f filter  o sort  / search  \
    1-4 details  PgUp/PgDn  q quit";

const FILTERS: [&str; 7] = [
    "all", "active", "inactive", "failed", "enabled", "disabled",
    "masked",
];

const PARTS: &str =
    "1 Overview   2 Processes   3 Dependencies   4 Unit";

pub fn screen(frame: &mut Frame<'_>, body: Body<'_>) {
    let Body {
        state,
        theme,
        panes,
    } = body;
    let count = |active: &[&str]| {
        state
            .units
            .iter()
            .filter(|unit| active.contains(&unit.active.as_str()))
            .count()
    };
    let active = count(&["active"]);
    let failed = count(&["failed"]);
    let inactive = count(&["inactive", "unloaded"]);
    let filter = FILTERS.get(state.filter).copied().unwrap_or("all");
    frame.render_widget(
        Paragraph::new(format!(
            " {active} active · {inactive} inactive · {failed} failed\n \
             {}  ·  {filter}  ·  / {}",
            state.kind.label(),
            escape_control(&state.search)
        )),
        panes.subtitle,
    );
    let [left, right] = Layout::horizontal([
        Constraint::Percentage(47),
        Constraint::Percentage(53),
    ])
    .areas(panes.body);
    _units(
        frame,
        Region {
            state: &mut *state,
            theme,
            area: left,
        },
    );
    _detail(
        frame,
        &Region {
            state: &*state,
            theme,
            area: right,
        },
    );
    frame.render_widget(Paragraph::new(UNIT_KEYS), panes.footer);
}

fn _units(frame: &mut Frame<'_>, region: Region<&mut State>) {
    let Region { state, theme, area } = region;
    let style = RowStyle {
        kind: state.kind,
        width: usize::from(area.width.saturating_sub(23)).max(4),
        theme,
    };
    let rows: Vec<_> = state
        .visible()
        .into_iter()
        .map(|unit| _row(unit, style))
        .collect();
    let title = match state.kind {
        Kind::Service => " Services / CPU / RAM ",
        Kind::Timer => " Timers / Next ",
        Kind::Socket => " Sockets ",
    };
    let list = theme.select(Highlight {
        list: List::new(rows).block(theme.panel(Panel {
            title,
            focused: true,
        })),
        focused: true,
    });
    frame.render_stateful_widget(list, area, &mut state.list);
}

fn _row(unit: &Unit, style: RowStyle) -> ListItem<'static> {
    let RowStyle { kind, width, theme } = style;
    let (dot, color) = match unit.active.as_str() {
        "active" => ("●", theme.success),
        "failed" => ("✕", theme.error),
        "activating" | "deactivating" | "reloading" => {
            ("◐", theme.warning)
        }
        _ => ("○", theme.muted),
    };
    let name =
        unit.name.strip_suffix(kind.suffix()).unwrap_or(&unit.name);
    let name: String =
        escape_control(name).chars().take(width).collect();
    let metric = match kind {
        Kind::Service => format!(
            " {:>7} {:>9}",
            unit.stats.cpu(),
            bytes(unit.stats.memory)
        ),
        Kind::Timer => {
            format!(
                " {}",
                unit.next.map_or_else(|| "-".into(), duration)
            )
        }
        Kind::Socket => format!(" {}", unit.state()),
    };
    ListItem::new(Line::from(vec![
        Span::styled(format!("{dot} "), Style::new().fg(color)),
        Span::raw(format!("{name:<width$}")),
        Span::styled(metric, theme.muted_style()),
    ]))
}

fn _detail(frame: &mut Frame<'_>, region: &Region<&State>) {
    let &Region { state, theme, area } = region;
    let title = state.selected().map_or_else(
        || " Details ".into(),
        |unit| format!(" {} ", escape_control(&unit.name)),
    );
    let lines = match state.part {
        1 => &state.detail.processes,
        2 => &state.detail.dependencies,
        3 => &state.detail.files,
        _ => &state.detail.overview,
    };
    let mut text =
        vec![Line::styled(PARTS, theme.heading()), Line::raw("")];
    text.extend(
        lines.iter().map(|line| Line::raw(escape_control(line))),
    );
    if lines.is_empty() {
        text.push(Line::raw("No information available"));
    }
    frame.render_widget(
        Paragraph::new(text)
            .scroll((state.offset, 0))
            .wrap(Wrap { trim: false })
            .block(theme.panel(Panel {
                title: &title,
                focused: false,
            })),
        area,
    );
}
