use super::{
    Detail, Popup,
    files::Preview,
    picker::{Picker, Row},
};
use ratatui::{
    Frame,
    crossterm::event::KeyCode,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Stylize},
    text::{Line, Span},
    widgets::{Clear, List, ListItem, Padding, Paragraph, Wrap},
};
use tui::{Scene, Theme};

struct PickerView<'a> {
    _area: Rect,
    _picker: &'a mut Picker,
    _theme: Theme,
}

struct TextView<'a> {
    _area: Rect,
    _page: Page<'a>,
    _theme: Theme,
}

#[derive(Clone, Copy)]
struct Entry<'a> {
    _index: usize,
    _row: &'a Row,
}

struct Page<'a> {
    _title: &'a str,
    _text: &'a str,
    _scroll: u16,
    _footer: &'a str,
}

pub const HELP: &str = concat!(
    "↑↓ / j k    Move\n",
    "Enter       Open directory / inspect\n",
    "Backspace   Parent directory\n",
    "/           Fuzzy search within this directory\n",
    "Space       Mark or unmark\n",
    "e           Encrypt\n",
    "d           Decrypt\n",
    "v           View decrypted content\n",
    "i           Inspect encryption\n",
    "s / V       Sign / verify\n",
    "h / K       Home / keyring\n",
    "r           Refresh directory\n",
    "E           Show full last result\n",
    "x           Cancel running operation\n",
    "q / Esc     Quit / close"
);

pub const fn scroll(offset: &mut u16, key: KeyCode) {
    match key {
        KeyCode::Down | KeyCode::Char('j') => {
            *offset = offset.saturating_add(1);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            *offset = offset.saturating_sub(1);
        }
        KeyCode::PageDown => *offset = offset.saturating_add(10),
        KeyCode::PageUp => *offset = offset.saturating_sub(10),
        KeyCode::Home => *offset = 0,
        _ => {}
    }
}

pub fn popup(frame: &mut Frame<'_>, scene: Scene<&mut Popup>) {
    let Scene {
        state: popup,
        theme,
    } = scene;
    if matches!(popup, Popup::Closed) {
        return;
    }
    let area = _center(frame.area());
    frame.render_widget(Clear, area);
    if let Popup::Pick(picker) = popup {
        let view = PickerView {
            _area: area,
            _picker: picker,
            _theme: theme,
        };
        _picker(frame, view);
        return;
    }
    if let Some(page) = _page(popup) {
        let view = TextView {
            _area: area,
            _page: page,
            _theme: theme,
        };
        _text(frame, view);
    }
}

fn _page(popup: &Popup) -> Option<Page<'_>> {
    match popup {
        Popup::Review {
            action,
            text,
            scroll,
            ..
        } => Some(Page {
            _title: action,
            _text: text,
            _scroll: *scroll,
            _footer: "Enter replaces · Esc cancels",
        }),
        Popup::Default { text, .. } => Some(Page {
            _title: " Default key ",
            _text: text,
            _scroll: 0,
            _footer: "Enter saves · Esc cancels",
        }),
        Popup::Detail {
            title,
            content,
            scroll,
        } => Some(Page {
            _title: title,
            _text: _detail(content),
            _scroll: *scroll,
            _footer: "↑↓ scroll · Esc closes",
        }),
        Popup::Closed | Popup::Pick(_) => None,
    }
}

fn _detail(content: &Detail) -> &str {
    match content {
        Detail::Text(text)
        | Detail::Preview(Preview::Contents(text)) => text.as_str(),
        Detail::Preview(Preview::Text(text)) => text.as_str(),
    }
}

fn _picker(frame: &mut Frame<'_>, view: PickerView<'_>) {
    let PickerView {
        _area: area,
        _picker: picker,
        _theme: theme,
    } = view;
    let block = theme
        .panel(::tui::Panel {
            title: picker.title,
            focused: true,
        })
        .padding(Padding::horizontal(1));
    let inner = block.inner(area);
    let description = if picker.subtitle.is_empty() { 0 } else { 2 };
    let [description, query, rows, footer] = Layout::vertical([
        Constraint::Length(description),
        Constraint::Length(u16::from(picker.searchable())),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(inner);
    frame.render_widget(block, area);
    frame.render_widget(
        Paragraph::new(picker.subtitle.as_str())
            .wrap(Wrap { trim: true }),
        description,
    );
    frame.render_widget(_query(picker, theme), query);
    let entries = picker
        .visible()
        .map(|(index, row)| {
            _entry(
                picker,
                Entry {
                    _index: index,
                    _row: row,
                },
            )
        })
        .collect::<Vec<_>>();
    frame.render_stateful_widget(
        theme.select(::tui::Highlight {
            list: List::new(entries),
            focused: true,
        }),
        rows,
        &mut picker.cursor,
    );
    frame.render_widget(
        Paragraph::new(picker.footer()).add_modifier(Modifier::DIM),
        footer,
    );
}

fn _query(picker: &Picker, theme: Theme) -> Paragraph<'static> {
    let text = if picker.query.is_empty() {
        "Filter by name or fingerprint"
    } else {
        picker.query.as_str()
    };
    Paragraph::new(Line::from(vec![
        Span::styled("⌕  ", theme.heading()),
        Span::raw(tui::escape_control(text)),
    ]))
}

// key rows show the identity over a dimmed fingerprint
fn _entry<'a>(picker: &Picker, entry: Entry<'_>) -> ListItem<'a> {
    let Entry {
        _index: index,
        _row: row,
    } = entry;
    let marked = picker.marked.entries().contains(&index);
    let mark = if marked { "● " } else { "" };
    let Some(key) = picker.key_at(index) else {
        let label = tui::escape_control(&row.label);
        return ListItem::new(format!("{mark}{label}"));
    };
    let identity = if key.identity.is_empty() {
        "Unnamed key"
    } else {
        &key.identity
    };
    ListItem::new(vec![
        Line::from(format!(
            "{mark}{}",
            tui::escape_control(identity)
        )),
        Line::from(Span::raw(format!("  {}", key.fingerprint)))
            .add_modifier(Modifier::DIM),
    ])
}

fn _text(frame: &mut Frame<'_>, view: TextView<'_>) {
    let TextView {
        _area: area,
        _page: page,
        _theme: theme,
    } = view;
    let block = theme
        .panel(::tui::Panel {
            title: page._title,
            focused: true,
        })
        .padding(Padding::horizontal(1));
    let [text_area, footer_area] =
        Layout::vertical([Constraint::Min(1), Constraint::Length(1)])
            .areas(block.inner(area));
    frame.render_widget(block, area);
    let displayed = page
        ._text
        .lines()
        .map(tui::escape_control)
        .collect::<Vec<_>>()
        .join("\n");
    frame.render_widget(
        Paragraph::new(displayed)
            .wrap(Wrap { trim: false })
            .scroll((page._scroll, 0)),
        text_area,
    );
    frame.render_widget(
        Paragraph::new(page._footer).add_modifier(Modifier::DIM),
        footer_area,
    );
}

fn _center(area: Rect) -> Rect {
    let [_, row, _] = Layout::vertical([
        Constraint::Percentage(12),
        Constraint::Percentage(76),
        Constraint::Percentage(12),
    ])
    .areas(area);
    let width = row.width.saturating_sub(4).min(96);
    Rect::new(
        row.x.saturating_add(row.width.saturating_sub(width) / 2),
        row.y,
        width,
        row.height,
    )
}
