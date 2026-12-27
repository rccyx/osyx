use super::{_center, _footer, Footer, Size};
use crate::browser::{
    files::{Choice, Pick, Selected},
    popup::{DeleteGroup, DeleteReview, Review, TransferRow},
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Clear, List, ListItem, ListState, Paragraph, Wrap},
};
use std::{collections::HashSet, ffi::OsStr};
use tui::{Highlight, Panel, Scene, Theme, escape_control};

pub struct TransferView<'a> {
    pub review: &'a mut Review,
    pub error: Option<&'a str>,
}

pub struct DeleteView<'a> {
    pub review: &'a mut DeleteReview,
    pub error: Option<&'a str>,
}

pub struct ReviewView<'a> {
    pub area: Rect,
    pub title: &'a str,
    pub caption: String,
    pub rows: Vec<ListItem<'static>>,
    pub cursor: &'a mut ListState,
    pub footer: &'a str,
    pub error: Option<&'a str>,
}

struct Labels<'a> {
    duplicates: HashSet<&'a OsStr>,
    theme: Theme,
}

pub fn transfer(
    frame: &mut Frame<'_>,
    scene: Scene<TransferView<'_>>,
) {
    let Scene { state, theme } = scene;
    let review = state.review;
    let area = _center(
        frame.area(),
        Size {
            width: 90,
            height: _height(review.entries.len()),
        },
    );
    let labels = Labels {
        duplicates: review.duplicates(),
        theme,
    };
    let rows =
        review.entries.iter().map(|row| labels._row(row)).collect();
    let caption = format!(
        "To: {}\n{} selected",
        escape_control(&review.path.display().to_string()),
        review.entries.len()
    );
    let title = if review.moving {
        " Review move "
    } else {
        " Review copy "
    };
    self::review(
        frame,
        Scene {
            state: ReviewView {
                area,
                title,
                caption,
                rows,
                cursor: &mut review.cursor,
                footer: "s skip/restore   r replace   Enter confirm   Esc cancel",
                error: state.error,
            },
            theme,
        },
    );
}

pub fn delete(frame: &mut Frame<'_>, scene: Scene<DeleteView<'_>>) {
    let Scene { state, theme } = scene;
    let review = state.review;
    let area = _center(
        frame.area(),
        Size {
            width: 90,
            height: _height(review.count()),
        },
    );
    let style = Style::new().fg(theme.error);
    let rows = review
        .groups
        .iter()
        .flat_map(|group| {
            let roots = group.plan.roots().iter();
            roots.map(move |entry| _deleted(group, entry))
        })
        .map(|text| ListItem::new(Line::styled(text, style)))
        .collect();
    let caption = format!(
        "{} selected · folders include all contents",
        review.count()
    );
    self::review(
        frame,
        Scene {
            state: ReviewView {
                area,
                title: " Review permanent deletion ",
                caption,
                rows,
                cursor: &mut review.cursor,
                footer: "Enter permanently delete   Esc cancel",
                error: state.error,
            },
            theme,
        },
    );
}

pub fn review(frame: &mut Frame<'_>, scene: Scene<ReviewView<'_>>) {
    let Scene { state, theme } = scene;
    frame.render_widget(Clear, state.area);
    let panel = theme.panel(Panel {
        title: state.title,
        focused: true,
    });
    let inner = panel.inner(state.area);
    frame.render_widget(panel, state.area);
    let [caption, body, footer] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(1),
        Constraint::Length(if state.error.is_some() { 2 } else { 1 }),
    ])
    .areas(inner);
    frame.render_widget(
        Paragraph::new(state.caption).wrap(Wrap { trim: false }),
        caption,
    );
    frame.render_stateful_widget(
        theme.select(Highlight {
            list: List::new(state.rows),
            focused: true,
        }),
        body,
        state.cursor,
    );
    _footer(
        frame,
        Scene {
            state: Footer {
                area: footer,
                keys: state.footer,
                error: state.error,
            },
            theme,
        },
    );
}

impl Labels<'_> {
    fn _row(&self, row: &TransferRow) -> ListItem<'static> {
        let (label, color) = self._label(row.pick.as_ref());
        ListItem::new(Line::from(vec![
            Span::styled(
                format!("{label:<15}"),
                Style::new().fg(color),
            ),
            Span::raw(escape_control(
                &row.path.display().to_string(),
            )),
        ]))
    }

    fn _label(&self, pick: Option<&Pick>) -> (&'static str, Color) {
        let theme = self.theme;
        let Some(pick) = pick else {
            return ("Already there", theme.muted);
        };
        let duplicate =
            self.duplicates.contains(pick.name.as_os_str());
        match pick.choice {
            Choice::Skip => ("Skip", theme.muted),
            _ if duplicate => ("Duplicate", theme.warning),
            Choice::Create => ("New", theme.success),
            Choice::Pending => ("Collision", theme.warning),
            Choice::Replace => ("Replace", theme.warning),
        }
    }
}

fn _deleted(group: &DeleteGroup, entry: &Selected) -> String {
    let path = group.path.join(&entry.name);
    let slash = if entry.directory { "/" } else { "" };
    format!("{}{slash}", escape_control(&path.display().to_string()))
}

// the list grows with its rows, inside the room the frame allows
fn _height(rows: usize) -> u16 {
    u16::try_from(rows.saturating_add(8))
        .unwrap_or(u16::MAX)
        .max(11)
}
