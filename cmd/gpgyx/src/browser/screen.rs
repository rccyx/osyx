use super::{State, search::Search, view};
use file_tree::Entry;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{List, ListItem, Padding, Paragraph},
};
use std::path::Path;
use tui::{Scene, Theme};

#[derive(Clone, Copy)]
struct Header<'a> {
    _area: Rect,
    _state: &'a State,
    _theme: Theme,
}

struct FileList<'a> {
    _area: Rect,
    _state: &'a mut State,
    _theme: Theme,
}

#[derive(Clone, Copy)]
struct Selection<'a> {
    _area: Rect,
    _state: &'a State,
    _theme: Theme,
}

#[derive(Clone, Copy)]
struct StatusBar<'a> {
    _status: Rect,
    _footer: Rect,
    _state: &'a State,
    _theme: Theme,
}

const SHORTCUTS: &str = concat!(
    " / Search    Space Mark    e Encrypt    d Decrypt    ",
    "v View    ? More"
);

pub fn draw(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    let [header, body, status, footer] = Layout::vertical([
        Constraint::Length(if state._search.is_some() {
            3
        } else {
            2
        }),
        Constraint::Min(3),
        Constraint::Length(1),
        Constraint::Length(2),
    ])
    .areas(frame.area());
    let [files, selected] = Layout::horizontal([
        Constraint::Percentage(62),
        Constraint::Percentage(38),
    ])
    .areas(body);
    _header(
        frame,
        Header {
            _area: header,
            _state: state,
            _theme: theme,
        },
    );
    _files(
        frame,
        FileList {
            _area: files,
            _state: state,
            _theme: theme,
        },
    );
    _selection(
        frame,
        Selection {
            _area: selected,
            _state: state,
            _theme: theme,
        },
    );
    _status(
        frame,
        StatusBar {
            _status: status,
            _footer: footer,
            _state: state,
            _theme: theme,
        },
    );
    view::popup(
        frame,
        Scene {
            state: &mut state._popup,
            theme,
        },
    );
}

fn _header(frame: &mut Frame<'_>, header: Header<'_>) {
    let Header {
        _area: area,
        _state: state,
        _theme: theme,
    } = header;
    let path =
        tui::escape_control(&state._directory.to_string_lossy());
    let mut lines = vec![
        Line::from(vec![
            Span::styled(
                " gpgyx ",
                theme.heading().add_modifier(Modifier::REVERSED),
            ),
            Span::raw("  OpenPGP"),
        ]),
        Line::from(Span::styled(
            format!(" {path}"),
            Style::default().add_modifier(Modifier::DIM),
        )),
    ];
    if let Some(search) = &state._search {
        let verb = if search.editing {
            "Type to filter · Enter uses results"
        } else {
            "/ edits · Esc closes"
        };
        let query = tui::escape_control(&search.query);
        lines.push(Line::from(vec![
            Span::styled(" / ", theme.heading()),
            Span::raw(query),
            Span::styled(
                format!("   {verb}"),
                Style::default().add_modifier(Modifier::DIM),
            ),
        ]));
    }
    frame.render_widget(Paragraph::new(lines), area);
}

fn _files(frame: &mut Frame<'_>, list: FileList<'_>) {
    let FileList {
        _area: area,
        _state: state,
        _theme: theme,
    } = list;
    let entries = state.rows();
    let rows = entries.iter().map(|entry| {
        let marked = state._marked.entries().contains(&entry.path);
        let mark = if marked { "● " } else { "  " };
        let style = if entry.kind.is_dir() {
            theme.heading()
        } else {
            Style::default()
        };
        ListItem::new(Line::from(vec![
            Span::styled(mark, theme.heading()),
            Span::styled(_label(state, entry), style),
        ]))
    });
    let title = state
        ._search
        .as_ref()
        .map_or_else(|| " Files ".into(), _search_title);
    let panel = theme
        .panel(::tui::Panel {
            title: title.as_str(),
            focused: true,
        })
        .padding(Padding::horizontal(1));
    if let Some(search) = &state._search
        && entries.is_empty()
    {
        let message = if search.scanning {
            "Searching…"
        } else {
            "No matches"
        };
        frame.render_widget(
            Paragraph::new(message).block(panel),
            area,
        );
        return;
    }
    let widget = theme.select(::tui::Highlight {
        list: List::new(rows).block(panel),
        focused: true,
    });
    frame.render_stateful_widget(widget, area, &mut state._cursor);
}

fn _selection(frame: &mut Frame<'_>, selection: Selection<'_>) {
    let Selection {
        _area: area,
        _state: state,
        _theme: theme,
    } = selection;
    let marks = state._marked.entries();
    let name = _selection_title(marks.len());
    let panel = theme
        .panel(::tui::Panel {
            title: name.as_str(),
            focused: false,
        })
        .padding(Padding::horizontal(1));
    if marks.is_empty() {
        let fallback = state
            ._selected()
            .map_or_else(|| "No files here".into(), _name);
        let text = vec![
            Line::from(fallback),
            Line::from(Span::styled(
                "Space adds files to the selection",
                Style::default().add_modifier(Modifier::DIM),
            )),
        ];
        frame.render_widget(Paragraph::new(text).block(panel), area);
        return;
    }
    let rows = marks.iter().map(|path| {
        let label =
            path.strip_prefix(&state._directory).unwrap_or(path);
        ListItem::new(tui::escape_control(&label.to_string_lossy()))
    });
    frame.render_widget(List::new(rows).block(panel), area);
}

fn _status(frame: &mut Frame<'_>, bar: StatusBar<'_>) {
    let StatusBar {
        _status: status,
        _footer: footer,
        _state: state,
        _theme: theme,
    } = bar;
    let message = state._message.lines().next().unwrap_or("");
    frame.render_widget(
        Paragraph::new(format!(" {}", tui::escape_control(message)))
            .style(theme.message(state._error)),
        status,
    );
    let key = tui::escape_control(&state._default_name());
    let dim = Style::default().add_modifier(Modifier::DIM);
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(vec![
                Span::styled(" Default key ", theme.heading()),
                Span::raw(key),
                Span::styled("   h Home", dim),
            ]),
            Line::from(SHORTCUTS).add_modifier(Modifier::DIM),
        ]),
        footer,
    );
}

// search rows show their path below the directory, directories end in /
fn _label(state: &State, entry: &Entry) -> String {
    let name = if state._search.is_some() {
        let relative = entry
            .path
            .strip_prefix(&state._directory)
            .unwrap_or(&entry.path);
        tui::escape_control(&relative.to_string_lossy())
    } else {
        _name(&entry.path)
    };
    if entry.kind.is_dir() {
        format!("{name}/")
    } else {
        name
    }
}

fn _search_title(search: &Search) -> String {
    let progress = if search.scanning { " · scanning" } else { "" };
    let shown = search.rows.len();
    let matches =
        usize::try_from(search.matches).unwrap_or(usize::MAX);
    if shown < matches {
        format!(" Search · {shown} of {matches}{progress} ")
    } else {
        format!(" Search · {shown}{progress} ")
    }
}

fn _selection_title(count: usize) -> String {
    if count == 0 {
        " Selection ".into()
    } else {
        format!(" Selection · {count} ")
    }
}

fn _name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    tui::escape_control(&name.to_string_lossy())
}
