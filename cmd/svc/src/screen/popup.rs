use super::state::{Popup, State};
use crate::model::Action;
use ratatui::{
    Frame,
    layout::Rect,
    text::Line,
    widgets::{Clear, Paragraph, Wrap},
};
use tui::{Panel, Scene, escape_control};

struct Card {
    title: String,
    text: String,
}

pub fn draw(frame: &mut Frame<'_>, scene: Scene<&State>) {
    let Scene { state, theme } = scene;
    let Some(popup) = &state.popup else { return };
    let Card { title, text } = _card(popup, state);
    let full = frame.area();
    let width = full.width.min(76);
    let height = full.height.min(
        u16::try_from(text.lines().count().saturating_add(4))
            .unwrap_or(u16::MAX),
    );
    let area = Rect::new(
        full.x.saturating_add(full.width.saturating_sub(width) / 2),
        full.y
            .saturating_add(full.height.saturating_sub(height) / 2),
        width,
        height,
    );
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(
            text.lines()
                .map(|line| Line::raw(escape_control(line)))
                .collect::<Vec<_>>(),
        )
        .wrap(Wrap { trim: false })
        .block(theme.panel(Panel {
            title: &title,
            focused: true,
        })),
        area,
    );
}

fn _card(popup: &Popup, state: &State) -> Card {
    let (title, text) = match popup {
        Popup::Actions {
            name,
            actions,
            selected,
        } => (name.clone(), _menu(actions, *selected)),
        Popup::Review { name, action } => (
            "Review".into(),
            format!(
                "{} {name}?\n\ny / Enter confirm   n / Esc cancel",
                action.label()
            ),
        ),
        Popup::Search => (
            "Search".into(),
            format!("/ {}\n\nEnter apply   Esc close", state.search),
        ),
        Popup::Entry(entry) => (
            "Journal entry".into(),
            format!(
                "{}\n\n{}",
                entry.line(),
                serde_json::to_string_pretty(&entry.raw)
                    .unwrap_or_default()
            ),
        ),
        Popup::Export(path) => (
            "Export JSON lines".into(),
            format!("Path: {path}\n\nEnter save   Esc cancel"),
        ),
        Popup::Filter { query, scope } => (
            "Journal filters".into(),
            format!(
                "b  Boot       {}\n\
                 p  Priority   {}\n\
                 s  Scope      {}\n\
                 u  Unit       {}\n\
                 k  Kernel     {}\n\
                 \n\
                 Enter apply   Esc cancel",
                query.boot.as_deref().unwrap_or("all"),
                query.priority.as_deref().unwrap_or("all"),
                scope.label(),
                query.unit.as_deref().unwrap_or("all"),
                query.kernel
            ),
        ),
    };
    Card { title, text }
}

fn _menu(actions: &[Action], selected: usize) -> String {
    actions
        .iter()
        .enumerate()
        .map(|(index, action)| {
            let marker = if index == selected { "›" } else { " " };
            format!("{marker} {}", action.label())
        })
        .chain([
            String::new(),
            "Enter select   l logs   Esc back".into(),
        ])
        .collect::<Vec<_>>()
        .join("\n")
}
