mod review;

use super::{
    pane::Pane,
    state::{Focus, Pick, Popup, State},
};
use crate::store::Entry;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Clear, List, ListItem, Paragraph, Wrap},
};
use std::path::Path;
use tui::{Highlight, Panel, Region, Scene};

pub(super) fn draw(
    frame: &mut Frame<'_>,
    Scene { state, theme }: Scene<&mut State<'_>>,
) {
    let area = frame.area();
    if area.width < 54 || area.height < 12 {
        frame.render_widget(
            Paragraph::new(
                "Enlarge the terminal to at least 54 × 12",
            ),
            area,
        );
        return;
    }
    let [body, status, footer] = Layout::vertical([
        Constraint::Min(6),
        Constraint::Length(2),
        Constraint::Length(2),
    ])
    .areas(area);
    _body(
        frame,
        Region {
            state,
            theme,
            area: body,
        },
    );
    frame.render_widget(
        Paragraph::new(tui::escape_control(&state.message))
            .wrap(Wrap { trim: false })
            .style(theme.message(state.failed)),
        status,
    );
    frame.render_widget(
        Paragraph::new(_keys(state))
            .wrap(Wrap { trim: false })
            .style(theme.muted_style()),
        footer,
    );
    if let Some(popup) = &state.popup {
        _popup(
            frame,
            Scene {
                state: popup,
                theme,
            },
        );
    }
}

const fn _keys(state: &State<'_>) -> &'static str {
    match (state.focus, state.picker.is_some(), state.can_mark()) {
        (Focus::Actions, _, _) => {
            "↑↓ select action  Enter activate  Tab change pane"
        }
        (_, true, false) => {
            "↑↓ select  →/Enter open  ← parent  Tab change pane · Open folder is destination"
        }
        _ => {
            "↑↓ select  →/Enter open  ← parent  Space mark files or folders  Tab change pane"
        }
    }
}

fn _body(
    frame: &mut Frame<'_>,
    Region { state, theme, area }: Region<&mut State<'_>>,
) {
    let [panes, menu] = Layout::horizontal([
        Constraint::Min(32),
        Constraint::Length(22),
    ])
    .areas(area);
    _panes(
        frame,
        Region {
            state,
            theme,
            area: panes,
        },
    );
    let actions = state
        .action_list()
        .iter()
        .map(|action| ListItem::new(action.label()));
    let focused = state.focus == Focus::Actions;
    let list = List::new(actions).block(theme.panel(Panel {
        title: " Actions ",
        focused,
    }));
    frame.render_stateful_widget(
        theme.select(Highlight { list, focused }),
        menu,
        &mut state.actions,
    );
}

fn _panes(
    frame: &mut Frame<'_>,
    Region { state, theme, area }: Region<&mut State<'_>>,
) {
    let main = &mut state.main;
    let focused = state.focus == Focus::Main;
    let Some(picker) = &mut state.picker else {
        _pane(
            frame,
            Region {
                state: PaneView {
                    title: "vlt",
                    pane: main,
                    focused,
                },
                theme,
                area,
            },
        );
        return;
    };
    let [left, right] = Layout::horizontal([
        Constraint::Percentage(50),
        Constraint::Percentage(50),
    ])
    .areas(area);
    let (main_title, other_title) = match picker.mode {
        Pick::Import => ("vlt destination", "Local source"),
        Pick::Export => ("vlt source", "Local destination"),
        Pick::Move => ("vlt source", "vlt destination"),
    };
    _pane(
        frame,
        Region {
            state: PaneView {
                title: main_title,
                pane: main,
                focused,
            },
            theme,
            area: left,
        },
    );
    _pane(
        frame,
        Region {
            state: PaneView {
                title: other_title,
                pane: &mut picker.pane,
                focused: state.focus == Focus::Other,
            },
            theme,
            area: right,
        },
    );
}

struct PaneView<'a, 'vlt> {
    title: &'static str,
    pane: &'a mut Pane<'vlt>,
    focused: bool,
}

fn _pane(
    frame: &mut Frame<'_>,
    Region { state, theme, area }: Region<PaneView<'_, '_>>,
) {
    let PaneView {
        title,
        pane,
        focused,
    } = state;
    let title = format!(" {title} · {} ", _path(&pane.path));
    let rows = pane.entries.iter().map(|entry| _row(entry, pane));
    let mut panel = theme.panel(Panel {
        title: &title,
        focused,
    });
    if let Some(query) = &pane.query {
        panel = panel.title_bottom(format!(
            " Search · {} ",
            tui::escape_control(query)
        ));
    } else if !pane.marks.entries().is_empty() {
        panel = panel.title_bottom(format!(
            " {} marked ",
            pane.marks.entries().len()
        ));
    }
    let list = List::new(rows).block(panel);
    frame.render_stateful_widget(
        theme.select(Highlight { list, focused }),
        area,
        &mut pane.cursor,
    );
}

fn _row(entry: &Entry, pane: &Pane<'_>) -> ListItem<'static> {
    let label = if pane.query.is_some() {
        _entry(entry)
    } else {
        tui::escape_control(&entry.name.to_string_lossy())
    };
    let mark = if pane.marks.entries().contains(&entry.path) {
        "* "
    } else {
        "  "
    };
    let slash = if entry.directory { "/" } else { "" };
    ListItem::new(format!("{mark}{label}{slash}"))
}

fn _popup(
    frame: &mut Frame<'_>,
    Scene { state, theme }: Scene<&Popup>,
) {
    let area =
        _modal(frame.area(), matches!(state, Popup::Review(_)));
    frame.render_widget(Clear, area);
    match state {
        Popup::Input(form) => {
            let block = theme.panel(Panel {
                title: form.kind.title(),
                focused: true,
            });
            let text = [
                Line::from(format!(
                    "{}▏",
                    tui::escape_control(&form.value)
                )),
                Line::raw(""),
                Line::styled(
                    "Enter confirm   Esc cancel",
                    theme.muted_style(),
                ),
            ];
            frame.render_widget(
                Paragraph::new(text.to_vec())
                    .block(block)
                    .wrap(Wrap { trim: false }),
                area,
            );
        }
        Popup::Review(confirmation) => review::draw(
            frame,
            Region {
                state: confirmation,
                theme,
                area,
            },
        ),
    }
}

fn _modal(area: Rect, review: bool) -> Rect {
    let height = if review {
        area.height.saturating_sub(4).min(21)
    } else {
        7
    };
    area.centered(
        Constraint::Length(area.width.saturating_sub(8).min(100)),
        Constraint::Length(height),
    )
}

fn _entry(entry: &Entry) -> String {
    _path(&entry.path.with_file_name(&entry.name))
}

fn _path(path: &Path) -> String {
    if path.as_os_str().is_empty() {
        return "/".into();
    }
    tui::escape_control(&path.to_string_lossy())
}
