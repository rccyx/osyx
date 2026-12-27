use super::{
    super::{browser::Browser, state::State},
    Pane, readout,
};
use crate::scan::{Span, Tree};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Color, Style},
    text::Line,
    widgets::{List, ListItem, ListState, Paragraph, Wrap},
};
use tui::{Highlight, Panel, Theme};

struct Listing<'a> {
    _pane: Pane<'a, &'a mut State>,
    _title: &'a str,
}

struct Row<'a> {
    _tree: &'a Tree,
    _browser: &'a Browser,
    _index: usize,
    _theme: Theme,
}

pub(super) fn draw(frame: &mut Frame, pane: Pane<'_, &mut State>) {
    let [list, details] = Layout::horizontal([
        Constraint::Percentage(70),
        Constraint::Percentage(30),
    ])
    .areas(pane._area);
    let browser = &pane._state.browser;
    let path = pane._tree.path(browser.current);
    let mode = if browser.apparent {
        "apparent"
    } else {
        "allocated"
    };
    let largest = if browser.largest {
        " · top 1000 files"
    } else {
        ""
    };
    let search = if browser.query.is_empty() {
        ""
    } else {
        " · search"
    };
    let title = format!(
        " {}   {mode}{largest}{search} ",
        tui::escape_control(&path.to_string_lossy())
    );
    let text = browser
        .selected()
        .and_then(|index| {
            let node = pane._tree.node(index)?;
            Some(readout::entry(node, &pane._tree.path(index)))
        })
        .unwrap_or_else(|| "No entries discovered here.".into());
    frame.render_widget(
        Paragraph::new(text)
            .block(pane._theme.panel(Panel {
                title: " Entry details",
                focused: pane._state.details,
            }))
            .wrap(Wrap { trim: false })
            .scroll((pane._state.scroll, 0)),
        details,
    );
    _listing(
        frame,
        Listing {
            _pane: Pane {
                _area: list,
                ..pane
            },
            _title: &title,
        },
    );
}

fn _listing(frame: &mut Frame, listing: Listing<'_>) {
    let Listing {
        _pane: pane,
        _title: title,
    } = listing;
    let Pane {
        _area: area,
        _state: state,
        _tree: tree,
        _theme: theme,
    } = pane;
    let focused = !state.details;
    let browser = &mut state.browser;
    let height = usize::from(area.height.saturating_sub(2)).max(1);
    let selected = browser.selection.selected().unwrap_or(0);
    let last_start = browser.rows.len().saturating_sub(height);
    let start = browser
        .selection
        .offset()
        .clamp(
            selected.saturating_add(1).saturating_sub(height),
            selected,
        )
        .min(last_start);
    *browser.selection.offset_mut() = start;
    let browser = &*browser;
    let rows =
        browser.rows.iter().skip(start).take(height).map(|index| {
            _row(&Row {
                _tree: tree,
                _browser: browser,
                _index: *index,
                _theme: theme,
            })
        });
    let list = theme.select(Highlight {
        list: List::new(rows)
            .block(theme.panel(Panel { title, focused })),
        focused,
    });
    let mut visible = ListState::default().with_selected(
        browser
            .selection
            .selected()
            .map(|index| index.saturating_sub(start)),
    );
    frame.render_stateful_widget(list, area, &mut visible);
}

// search hits and the largest files can sit deep below the current
// directory, so they show their path from it
fn _row(row: &Row<'_>) -> ListItem<'static> {
    let Row {
        _tree: tree,
        _browser: browser,
        _index: index,
        _theme: theme,
    } = row;
    let Some(node) = tree.node(*index) else {
        return ListItem::new("");
    };
    let name = if browser.largest || !browser.query.is_empty() {
        tree.relative(&Span {
            index: *index,
            base: Some(browser.current),
        })
        .to_string_lossy()
        .into_owned()
    } else {
        node.name.to_string_lossy().into_owned()
    };
    let tag = if node.boundary {
        "MOUNT"
    } else if node.symlink {
        "LINK "
    } else if node.directory {
        "DIR  "
    } else {
        "     "
    };
    let size = readout::size(node, browser.apparent);
    let total = tree.node(browser.current).map_or(0, |current| {
        readout::size(current, browser.apparent)
    });
    let percent = readout::percent(size, total);
    let filled = usize::from(percent / 10);
    let bar = "━".repeat(filled)
        + &"·".repeat(10_usize.saturating_sub(filled));
    let line = format!(
        "{:>10} {percent:>3}%  {bar}  {tag} {}",
        readout::bytes(size),
        tui::escape_control(&name)
    );
    let color = if node.directory {
        theme.accent()
    } else {
        Color::White
    };
    ListItem::new(Line::from(line)).style(Style::default().fg(color))
}
