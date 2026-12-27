use super::{_name, App};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Clear, Paragraph},
};
use tui::{Panel, Scene};

const KEYS: &str = "Enter confirm · Esc cancel";

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&App>) {
    let Scene { state: app, theme } = scene;
    let Some(pending) = &app.pending else { return };
    let rect = _centered(frame.area());
    let block = theme.panel(Panel {
        title: "Confirm",
        focused: true,
    });
    let [title, targets, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(block.inner(rect));
    let lines = _targets(app, usize::from(targets.height));
    let question = format!(
        "{} {} process(es)?",
        pending.action.label(),
        pending.ids.len()
    );
    frame.render_widget(Clear, rect);
    frame.render_widget(block, rect);
    frame.render_widget(
        Paragraph::new(question).style(theme.heading()),
        title,
    );
    frame.render_widget(Paragraph::new(lines), targets);
    frame.render_widget(
        Paragraph::new(KEYS).style(theme.muted_style()),
        footer,
    );
}

fn _centered(area: Rect) -> Rect {
    let width = area.width.saturating_sub(4).min(64);
    let height = area.height.saturating_sub(2).min(12);
    let x =
        area.width.saturating_sub(width).checked_div(2).unwrap_or(0);
    let y = area
        .height
        .saturating_sub(height)
        .checked_div(2)
        .unwrap_or(0);
    Rect::new(
        area.x.saturating_add(x),
        area.y.saturating_add(y),
        width,
        height,
    )
}

// when the targets overflow, the last line says how many are hidden
fn _targets(app: &App, capacity: usize) -> Vec<Line<'static>> {
    let Some(pending) = &app.pending else {
        return Vec::new();
    };
    let displayed = if pending.ids.len() > capacity {
        capacity.saturating_sub(1)
    } else {
        capacity
    };
    let mut lines: Vec<_> = pending
        .ids
        .iter()
        .take(displayed)
        .map(|id| {
            let name = app
                .snapshot
                .find(*id)
                .map_or_else(|| "(exited)".into(), _name);
            Line::raw(format!("{}  {name}", id.pid))
        })
        .collect();
    let remaining = pending.ids.len().saturating_sub(displayed);
    if remaining > 0 {
        lines.push(Line::raw(format!("and {remaining} more")));
    }
    lines
}
