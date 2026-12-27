use crate::{
    model::{Device, Request},
    prompt::{Fields, Prompt},
    qr::Code,
};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Rect, Size},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Clear, Paragraph, Wrap},
};
use tui::{Panel, Scene, Theme};

pub(super) enum Popup {
    Auth { prompt: Prompt, fields: Fields },
    Hidden { fields: Fields, device: Device },
    Confirm { title: String, request: Request },
    Qr(Code),
}

#[derive(Clone, Copy)]
pub(super) struct PopupView<'a> {
    pub popup: &'a Popup,
    pub error: Option<&'a str>,
}

pub(super) fn draw(
    frame: &mut Frame<'_>,
    scene: Scene<PopupView<'_>>,
) {
    let PopupView { popup, error } = scene.state;
    match popup {
        Popup::Auth { prompt, fields } => form(
            frame,
            Scene {
                state: FormView {
                    title: &prompt.title,
                    fields,
                    note: None,
                    error,
                },
                theme: scene.theme,
            },
        ),
        Popup::Hidden { fields, .. } => form(
            frame,
            Scene {
                state: FormView {
                    title: " Hidden network ",
                    fields,
                    note: Some("Enter the exact SSID."),
                    error,
                },
                theme: scene.theme,
            },
        ),
        Popup::Confirm { title, .. } => {
            let area = _area(frame.area(), Size::new(72, 9));
            frame.render_widget(Clear, area);
            frame.render_widget(
                Paragraph::new(format!(
                    "{title}\n\ny / Enter confirm    n / Esc cancel"
                ))
                .wrap(Wrap { trim: false })
                .block(scene.theme.panel(Panel {
                    title: " Review ",
                    focused: true,
                })),
                area,
            );
        }
        Popup::Qr(code) => _qr(
            frame,
            Scene {
                state: code,
                theme: scene.theme,
            },
        ),
    }
}

pub(super) struct FormView<'a> {
    pub title: &'a str,
    pub fields: &'a Fields,
    pub note: Option<&'a str>,
    pub error: Option<&'a str>,
}

pub(super) fn form(
    frame: &mut Frame<'_>,
    scene: Scene<FormView<'_>>,
) {
    let Scene { state, theme } = scene;
    let area = _area(frame.area(), Size::new(72, 15));
    if frame.area().width < 55 || frame.area().height < 18 {
        frame.render_widget(
            Paragraph::new(
                "Enlarge terminal to 55 × 18. Esc cancels.",
            ),
            frame.area(),
        );
        return;
    }
    let mut lines = Vec::new();
    if let Some(note) = state.note {
        lines.push(Line::styled(note, theme.muted_style()));
        lines.push(Line::raw(""));
    }
    if state.fields.name_required {
        lines.extend(_field(
            FieldView {
                label: "SSID / username",
                value: &state.fields.name,
                focused: !state.fields.secret_focused,
            },
            theme,
        ));
    }
    if state.fields.secret_required {
        let masked =
            "•".repeat(state.fields.secret.chars().count().min(64));
        lines.extend(_field(
            FieldView {
                label: "Password",
                value: &masked,
                focused: state.fields.secret_focused,
            },
            theme,
        ));
    }
    lines.push(Line::raw(
        "Tab next field   Enter submit   Esc cancel",
    ));
    if let Some(error) = state.error {
        lines.push(Line::styled(error, Style::new().fg(theme.error)));
    }
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }).block(
            theme.panel(Panel {
                title: state.title,
                focused: true,
            }),
        ),
        area,
    );
}

#[derive(Clone, Copy)]
struct FieldView<'a> {
    label: &'a str,
    value: &'a str,
    focused: bool,
}

fn _field(field: FieldView<'_>, theme: Theme) -> [Line<'static>; 3] {
    let FieldView {
        label,
        value,
        focused,
    } = field;
    [
        Line::styled(
            label.to_owned(),
            if focused {
                theme.heading()
            } else {
                theme.muted_style()
            },
        ),
        Line::from(vec![
            Span::raw(tui::escape_control(value)),
            Span::raw(if focused { "▏" } else { "" }),
        ]),
        Line::raw(""),
    ]
}

fn _qr(frame: &mut Frame<'_>, scene: Scene<&Code>) {
    let code = scene.state;
    let theme = scene.theme;
    let width = code.width.saturating_add(4).max(30);
    let height = code.height.saturating_add(5);
    let area = _area(frame.area(), Size::new(width, height));
    frame.render_widget(Clear, area);
    let panel = theme.panel(Panel {
        title: " Wi-Fi QR ",
        focused: true,
    });
    let inner = panel.inner(area);
    frame.render_widget(panel, area);
    if area.width < width || area.height < height {
        let notice = "Enlarge the terminal to show the complete QR. Esc closes.";
        frame.render_widget(
            Paragraph::new(notice).wrap(Wrap { trim: false }),
            inner,
        );
        return;
    }
    let heading = Rect::new(inner.x, inner.y, inner.width, 1);
    frame.render_widget(
        Paragraph::new(tui::escape_control(&code.name))
            .alignment(Alignment::Center),
        heading,
    );
    let image = Rect::new(
        inner.x.saturating_add(
            inner.width.saturating_sub(code.width).div_euclid(2),
        ),
        inner.y.saturating_add(1),
        code.width,
        code.height,
    );
    frame.render_widget(
        Paragraph::new(code.image.as_str())
            .style(Style::new().fg(Color::Black).bg(Color::White)),
        image,
    );
    let footer = Rect::new(inner.x, image.bottom(), inner.width, 1);
    frame.render_widget(
        Paragraph::new("Esc close · QR contains credentials")
            .alignment(Alignment::Center),
        footer,
    );
}

fn _area(area: Rect, size: Size) -> Rect {
    area.centered(
        Constraint::Length(size.width.min(area.width)),
        Constraint::Length(size.height.min(area.height)),
    )
}
