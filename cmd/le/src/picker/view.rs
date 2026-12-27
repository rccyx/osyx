use super::{
    state::{State, relative},
    worker::Scan,
};
use crate::envfile::{Binding, Bindings};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    text::{Line, Span},
    widgets::{Block, List, ListState, Paragraph, Wrap},
};
use tui::{Highlight, Panel, Region, Scene, Theme};

struct Table<'a> {
    bindings: &'a Bindings,
    cursor: &'a mut ListState,
    block: Block<'a>,
    focused: bool,
}

struct Source<'a> {
    key: &'a str,
    binding: &'a Binding,
    scan: Option<&'a Scan>,
    revealed: bool,
}

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    let [header, panes, status, keys] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(6),
        Constraint::Length(2),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    let root = state.scan.as_ref().map_or_else(String::new, |scan| {
        _text(&scan.root.to_string_lossy())
    });
    frame.render_widget(
        Line::from(vec![
            Span::styled(" LE  ", theme.heading()),
            Span::raw(root),
        ]),
        header,
    );
    let [left, right] = Layout::horizontal([
        Constraint::Percentage(42),
        Constraint::Percentage(58),
    ])
    .areas(panes);
    _files(
        frame,
        Region {
            area: left,
            state: &mut *state,
            theme,
        },
    );
    _values(
        frame,
        Region {
            area: right,
            state: &mut *state,
            theme,
        },
    );

    let notice = state
        .scan
        .as_ref()
        .and_then(|scan| scan.warning.as_deref())
        .unwrap_or(&state.notice);
    frame.render_widget(
        Paragraph::new(_text(notice))
            .wrap(Wrap { trim: false })
            .style(theme.message(!notice.is_empty())),
        status,
    );
    let help = if state.filtering {
        "Enter finish filter   Esc close filter"
    } else {
        "/ filter   Tab pane   Space mark   v reveal   Enter load   Esc cancel"
    };
    frame.render_widget(Paragraph::new(help), keys);
}

fn _files(frame: &mut Frame<'_>, region: Region<&mut State>) {
    let Region { area, state, theme } = region;
    let title = if state.filtering || !state.query.is_empty() {
        format!(" Filter › {} ", _text(&state.query))
    } else {
        " Files ".into()
    };
    let focused = !state.values_focused;
    let block = theme.panel(Panel {
        title: &title,
        focused,
    });
    let Some(scan) = &state.scan else {
        frame.render_widget(
            Paragraph::new("Scanning…").block(block),
            area,
        );
        return;
    };
    if state.rows.is_empty() {
        let empty = if state.query.is_empty() {
            "No dotenv files"
        } else {
            "No matching files"
        };
        frame.render_widget(Paragraph::new(empty).block(block), area);
        return;
    }
    let rows = state
        .rows
        .iter()
        .filter_map(|index| scan.files.get(*index))
        .map(|path| {
            let mark = state
                .marked
                .entries()
                .iter()
                .position(|marked| marked == path)
                .map_or_else(
                    || "   ".into(),
                    |index| format!("{}  ", index.saturating_add(1)),
                );
            Line::from(vec![
                Span::styled(mark, theme.heading()),
                Span::raw(_text(
                    &relative(path, &scan.root).to_string_lossy(),
                )),
            ])
        });
    let list = List::new(rows).block(block);
    frame.render_stateful_widget(
        theme.select(Highlight { list, focused }),
        area,
        &mut state.files_cursor,
    );
}

fn _values(frame: &mut Frame<'_>, region: Region<&mut State>) {
    let Region { area, state, theme } = region;
    let title = match state.marked.entries().len() {
        0 => " Variables ".into(),
        count => format!(" Variables · {count} selected "),
    };
    let focused = state.values_focused;
    let block = theme.panel(Panel {
        title: &title,
        focused,
    });
    if let Some(placeholder) = _placeholder(state, theme) {
        frame.render_widget(placeholder.block(block), area);
        return;
    }
    let Some(Ok(bindings)) = &state.preview else {
        return;
    };
    let [list, detail] = Layout::vertical([
        Constraint::Min(4),
        Constraint::Length(if state.revealed { 7 } else { 3 }),
    ])
    .areas(area);
    let table = Table {
        bindings,
        cursor: &mut state.keys_cursor,
        block,
        focused,
    };
    _table(
        frame,
        Region {
            area: list,
            state: table,
            theme,
        },
    );
    let selected = state
        .keys_cursor
        .selected()
        .and_then(|index| bindings.iter().nth(index));
    let Some((key, binding)) = selected else {
        return;
    };
    let source = Source {
        key,
        binding,
        scan: state.scan.as_ref(),
        revealed: state.revealed,
    };
    _source(
        frame,
        Region {
            area: detail,
            state: source,
            theme,
        },
    );
}

// what the pane says when there's no variable to list
fn _placeholder(
    state: &State,
    theme: Theme,
) -> Option<Paragraph<'static>> {
    let text = match &state.preview {
        Some(Err(error)) => {
            return Some(
                Paragraph::new(_text(&tui::error_chain(error)))
                    .style(theme.message(true))
                    .wrap(Wrap { trim: false }),
            );
        }
        Some(Ok(bindings)) if bindings.is_empty() => "No variables",
        Some(Ok(_)) => return None,
        None if state.has_request() => "Reading files…",
        None => "",
    };
    Some(Paragraph::new(text))
}

// values stay masked until the user reveals one
fn _table(frame: &mut Frame<'_>, region: Region<Table<'_>>) {
    let Region { area, state, theme } = region;
    let lines = state.bindings.iter().map(|(key, binding)| {
        let mask = if binding.value.is_empty() {
            "(empty)"
        } else {
            "••••"
        };
        Line::from(vec![
            Span::raw(key.as_str()),
            Span::styled(
                format!("  {mask}  {}", binding.change.label()),
                theme.message(false),
            ),
        ])
    });
    let list = List::new(lines).block(state.block);
    frame.render_stateful_widget(
        theme.select(Highlight {
            list,
            focused: state.focused,
        }),
        area,
        state.cursor,
    );
}

fn _source(frame: &mut Frame<'_>, region: Region<Source<'_>>) {
    let Region { area, state, theme } = region;
    let Source {
        key,
        binding,
        scan,
        revealed,
    } = state;
    let path = scan.map_or(binding.path.as_path(), |scan| {
        relative(&binding.path, &scan.root)
    });
    let location = format!(
        "{}:{}",
        _text(&path.to_string_lossy()),
        binding.line
    );
    let text = if revealed {
        format!("{key} · {location}\n{:?}", binding.value)
    } else {
        format!("{key} · {location}")
    };
    frame.render_widget(
        Paragraph::new(text).wrap(Wrap { trim: false }).block(
            theme.panel(Panel {
                title: " Source ",
                focused: revealed,
            }),
        ),
        area,
    );
}

fn _text(text: &str) -> String {
    text.chars()
        .map(|ch| if ch.is_control() { '�' } else { ch })
        .collect()
}
