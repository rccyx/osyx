mod destination;
mod review;

use super::super::{
    State,
    popup::{NameForm, Popup},
    work::Work,
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::Line,
    widgets::{Clear, Paragraph, Wrap},
};
use review::{DeleteView, TransferView};
use tui::{Panel, Scene, escape_control};

struct Running<'a> {
    task: &'a Work,
    progress: &'a str,
}

struct NameView<'a> {
    form: &'a NameForm,
    path: &'a str,
    error: Option<&'a str>,
}

struct Footer<'a> {
    area: Rect,
    keys: &'a str,
    error: Option<&'a str>,
}

#[derive(Clone, Copy)]
struct Size {
    width: u16,
    height: u16,
}

pub fn draw(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    if let Some(task) = &state.task {
        let running = Running {
            task,
            progress: &state.progress,
        };
        _running(
            frame,
            Scene {
                state: running,
                theme,
            },
        );
        return;
    }
    let path = state.pane().map_or_else(
        |_| String::new(),
        |pane| escape_control(&pane.path().display().to_string()),
    );
    let error = state.error.then(|| escape_control(&state.message));
    let error = error.as_deref();
    match &mut state.popup {
        Some(Popup::Destination(destination)) => {
            let view = destination::DestinationView {
                destination,
                panes: &state.panes,
                error,
            };
            destination::draw(frame, Scene { state: view, theme });
        }
        Some(Popup::Transfer(review)) => {
            let view = TransferView { review, error };
            review::transfer(frame, Scene { state: view, theme });
        }
        Some(Popup::Delete(review)) => {
            let view = DeleteView { review, error };
            review::delete(frame, Scene { state: view, theme });
        }
        Some(Popup::Name(form)) => {
            let view = NameView {
                form,
                path: &path,
                error,
            };
            _name(frame, Scene { state: view, theme });
        }
        None => (),
    }
}

fn _running(frame: &mut Frame<'_>, scene: Scene<Running<'_>>) {
    let Scene { state, theme } = scene;
    let area = _center(
        frame.area(),
        Size {
            width: 64,
            height: 7,
        },
    );
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(format!(
            "{}\n\nEsc cancel",
            escape_control(state.progress)
        ))
        .wrap(Wrap { trim: false })
        .block(theme.panel(Panel {
            title: state.task.operation.label(),
            focused: true,
        })),
        area,
    );
}

fn _name(frame: &mut Frame<'_>, scene: Scene<NameView<'_>>) {
    let Scene { state, theme } = scene;
    let area = _center(
        frame.area(),
        Size {
            width: 90,
            height: 9,
        },
    );
    frame.render_widget(Clear, area);
    let panel = theme.panel(Panel {
        title: state.form.mode.title(),
        focused: true,
    });
    let inner = panel.inner(area);
    frame.render_widget(panel, area);
    let [body, footer] = Layout::vertical([
        Constraint::Min(3),
        Constraint::Length(if state.error.is_some() { 2 } else { 1 }),
    ])
    .areas(inner);
    frame.render_widget(
        Paragraph::new(vec![
            Line::styled(state.path, theme.muted_style()),
            Line::raw(""),
            Line::styled(
                format!(
                    "› {}",
                    escape_control(&state.form.name.shown())
                ),
                theme.heading(),
            ),
        ])
        .wrap(Wrap { trim: false }),
        body,
    );
    _footer(
        frame,
        Scene {
            state: Footer {
                area: footer,
                keys: "Enter confirm   Ctrl+u clear   Esc cancel",
                error: state.error,
            },
            theme,
        },
    );
}

fn _footer(frame: &mut Frame<'_>, scene: Scene<Footer<'_>>) {
    let Scene { state, theme } = scene;
    let error = Style::new().fg(theme.error);
    let rows: Vec<_> = state
        .error
        .into_iter()
        .map(|message| Line::styled(message, error))
        .chain([Line::styled(state.keys, theme.muted_style())])
        .collect();
    frame.render_widget(
        Paragraph::new(rows).wrap(Wrap { trim: false }),
        state.area,
    );
}

fn _center(area: Rect, size: Size) -> Rect {
    let width = size.width.min(area.width);
    let height = size.height.min(area.height);
    Rect::new(
        area.x.saturating_add(area.width.saturating_sub(width) / 2),
        area.y
            .saturating_add(area.height.saturating_sub(height) / 2),
        width,
        height,
    )
}
