use super::state::{OptionRow, Popup, State};
use crate::model::Card;
use ::tui::{Highlight, Panel, Scene, Theme};
use ratatui::{
    Frame,
    layout::Constraint,
    style::{Color, Style},
    widgets::{Clear, List, ListItem, Paragraph, Wrap},
};

// a titled set of rows the popup shows as one list
struct Rows<'a> {
    title: &'a str,
    hint: &'a str,
    items: Vec<ListItem<'static>>,
}

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    let Some(popup) = &mut state.popup else {
        return;
    };
    let area = frame.area().centered(
        Constraint::Length(
            frame.area().width.saturating_sub(8).min(100),
        ),
        Constraint::Length(
            frame.area().height.saturating_sub(4).min(24),
        ),
    );
    frame.render_widget(Clear, area);
    match popup {
        Popup::Choices {
            title,
            rows,
            selection,
        } => {
            let rows = _choices(title, rows);
            frame.render_stateful_widget(
                _list(theme, rows),
                area,
                selection,
            );
        }
        Popup::Cards(selection) => {
            let rows = _cards(&state.snapshot.cards);
            frame.render_stateful_widget(
                _list(theme, rows),
                area,
                selection,
            );
        }
        Popup::Text(text) => {
            frame.render_widget(_text(theme, text), area);
        }
    }
}

fn _choices<'a>(title: &'a str, rows: &[OptionRow]) -> Rows<'a> {
    Rows {
        title,
        hint: " ↑↓ select · Enter apply · Esc cancel ",
        items: rows.iter().map(_choice).collect(),
    }
}

fn _choice(row: &OptionRow) -> ListItem<'static> {
    let (suffix, color) = if row.available {
        ("", Color::Gray)
    } else {
        (" · unavailable", Color::DarkGray)
    };
    ListItem::new(format!("{}{suffix}", row.label))
        .style(Style::default().fg(color))
}

fn _cards(cards: &[Card]) -> Rows<'static> {
    Rows {
        title: " Hardware profiles ",
        hint: " Enter profiles · Esc cancel ",
        items: cards
            .iter()
            .map(|card| ListItem::new(card.label.clone()))
            .collect(),
    }
}

fn _list(theme: Theme, rows: Rows<'_>) -> List<'_> {
    let Rows { title, hint, items } = rows;
    let block = theme
        .panel(Panel {
            title,
            focused: true,
        })
        .title_bottom(hint);
    theme.select(Highlight {
        list: List::new(items).block(block),
        focused: true,
    })
}

fn _text(theme: Theme, text: &str) -> Paragraph<'_> {
    let block = theme
        .panel(Panel {
            title: " Audio ",
            focused: true,
        })
        .title_bottom(" Enter / Esc close ");
    Paragraph::new(text).block(block).wrap(Wrap { trim: false })
}
