use super::form::{Form, Kind, Removal};
use ::tui::{Panel, Scene};
use ratatui::{
    Frame,
    layout::Constraint,
    style::{Color, Style},
    text::Line,
    widgets::{Clear, Paragraph, Wrap},
};

const MAX_WIDTH: u16 = 78;

const HEIGHT: u16 = 14;

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&Form>) {
    let Scene { state: form, theme } = scene;
    let area = frame.area();
    let popup = area.centered(
        Constraint::Length(
            area.width.saturating_sub(6).min(MAX_WIDTH),
        ),
        Constraint::Length(HEIGHT.min(area.height)),
    );
    let mut lines = match &form.kind {
        Kind::Remove(removal) => _removal(removal),
        _ => _fields(Scene { state: form, theme }),
    };
    if let Some(error) = &form.error {
        lines.extend(error.lines().map(|line| {
            Line::styled(
                line.to_owned(),
                Style::default().fg(theme.error),
            )
        }));
    }
    frame.render_widget(Clear, popup);
    frame.render_widget(
        Paragraph::new(lines)
            .block(theme.panel(Panel {
                title: form.title(),
                focused: true,
            }))
            .wrap(Wrap { trim: false }),
        popup,
    );
}

fn _fields(scene: Scene<&Form>) -> Vec<Line<'static>> {
    let Scene { state: form, theme } = scene;
    let mut lines = Vec::new();
    for field in form.fields() {
        let color = if field.focused {
            theme.accent()
        } else {
            Color::Gray
        };
        let cursor = if field.focused { "▏" } else { "" };
        lines.push(Line::styled(
            field.label,
            Style::default().fg(color),
        ));
        lines.push(Line::raw(format!("{}{cursor}", field.value)));
        lines.push(Line::raw(""));
    }
    lines.push(Line::raw(
        "Tab: next field   Enter: submit   Esc: cancel",
    ));
    lines
}

fn _removal(removal: &Removal) -> Vec<Line<'static>> {
    let Removal {
        name,
        path,
        confirmed,
    } = removal;
    if *confirmed {
        return vec![
            Line::raw(format!(
                "Second confirmation: delete {name} for good?"
            )),
            Line::raw(format!(
                "{} is removed permanently.",
                path.display()
            )),
            Line::raw(""),
            Line::raw("y: delete   n/Esc: cancel"),
        ];
    }
    vec![
        Line::raw(format!("Remove profile {name}?")),
        Line::raw(format!("Encrypted file: {}", path.display())),
        Line::raw(""),
        Line::raw("y: continue   n/Esc: cancel"),
    ]
}
