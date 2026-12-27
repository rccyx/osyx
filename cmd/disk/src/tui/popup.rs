use super::state::{Popup, State};
use ::tui::Scene;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    widgets::{Clear, List, ListItem, Paragraph, Wrap},
};

pub fn draw(frame: &mut Frame, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    let Some(popup) = &mut state.popup else {
        return;
    };
    let Some(area) = _area(frame.area()) else {
        return;
    };
    frame.render_widget(Clear, area);
    match popup {
        Popup::Text(text) => frame.render_widget(
            Paragraph::new(tui::escape_control(text))
                .wrap(Wrap { trim: false })
                .scroll((state.scroll, 0))
                .block(theme.panel(::tui::Panel {
                    title: " Information   ↑↓ scroll   Esc close",
                    focused: true,
                })),
            area,
        ),
        Popup::Location(path) => frame.render_widget(
            Paragraph::new(format!("{}▏", tui::escape_control(path)))
                .block(theme.panel(::tui::Panel {
                    title: " Directory   Enter open   Esc cancel",
                    focused: true,
                })),
            area,
        ),
        Popup::Mounts { rows, selection } => {
            let list = List::new(rows.iter().map(|mount| {
                ListItem::new(tui::escape_control(&format!(
                    "{}  {}  {}",
                    mount.target.display(),
                    mount.source,
                    mount.fstype
                )))
            }))
            .block(theme.panel(::tui::Panel {
                title: " Mounts   Enter open   Esc cancel",
                focused: true,
            }));
            frame.render_stateful_widget(
                theme.select(::tui::Highlight {
                    list,
                    focused: true,
                }),
                area,
                selection,
            );
        }
    }
}

// the middle 80% of the screen in both directions
fn _area(screen: Rect) -> Option<Rect> {
    let thirds = [
        Constraint::Percentage(10),
        Constraint::Percentage(80),
        Constraint::Percentage(10),
    ];
    let center = *Layout::vertical(thirds).split(screen).get(1)?;
    Layout::horizontal(thirds).split(center).get(1).copied()
}
