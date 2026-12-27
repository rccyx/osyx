use super::{_entry, _path};
use crate::{
    browser::state::{Confirmation, Review},
    store::{Direction, Transfer},
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};
use tui::{Panel, Region};

pub(super) fn draw(
    frame: &mut Frame<'_>,
    Region { state, theme, area }: Region<&Confirmation>,
) {
    let review = ReviewText::describe(&state.operation);
    let block = theme.panel(Panel {
        title: review.title,
        focused: true,
    });
    let [contents, buttons] =
        Layout::vertical([Constraint::Min(1), Constraint::Length(1)])
            .areas(block.inner(area));
    frame.render_widget(block, area);
    frame.render_widget(
        Paragraph::new(review.lines.join("\n"))
            .wrap(Wrap { trim: false })
            .scroll((state.offset, 0)),
        contents,
    );
    let selected = Style::new()
        .fg(theme.accent())
        .add_modifier(Modifier::BOLD | Modifier::UNDERLINED);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(
                "  Cancel  ",
                if state.confirm {
                    Style::default()
                } else {
                    selected
                },
            ),
            Span::styled(
                format!("  {}  ", review.action),
                if state.confirm {
                    selected
                } else {
                    Style::default()
                },
            ),
            Span::styled(
                "   ←→ choose · Enter apply",
                theme.muted_style(),
            ),
        ])),
        buttons,
    );
}

struct ReviewText {
    title: &'static str,
    action: &'static str,
    lines: Vec<String>,
}

impl ReviewText {
    fn describe(review: &Review) -> Self {
        match review {
            Review::Delete(entries) => Self {
                title: " Permanently delete ",
                action: "Delete",
                lines: entries.iter().map(_entry).collect(),
            },
            Review::Move {
                sources,
                destination,
            } => Self {
                title: " Review move ",
                action: "Move",
                lines: sources
                    .iter()
                    .map(|entry| {
                        format!(
                            "vlt / {}  →  vlt / {}",
                            _entry(entry),
                            _path(&destination.join(&entry.name))
                        )
                    })
                    .collect(),
            },
            Review::Transfer(transfer) => Self::_transfer(transfer),
        }
    }

    fn _transfer(transfer: &Transfer) -> Self {
        let importing =
            matches!(transfer.direction, Direction::Import);
        let (title, action, detail) = if importing {
            (
                " Review import ",
                "Import",
                "Encrypt with the recipient in .gpg-id",
            )
        } else {
            (
                " Review export ",
                "Export",
                "Writes plaintext to the local destinations below",
            )
        };
        let mut lines = vec![detail.to_owned(), String::new()];
        let (from_prefix, to_prefix) = if importing {
            ("", "vlt / ")
        } else {
            ("vlt / ", "")
        };
        for entry in &transfer.sources {
            let from = _entry(entry);
            let to = _path(&transfer.destination.join(&entry.name));
            lines.push(format!(
                "From  {from_prefix}{from}\nTo      {to_prefix}{to}"
            ));
        }
        Self {
            title,
            action,
            lines,
        }
    }
}
