use super::{
    popup,
    state::{Entry, State},
    status_view::describe_status,
};
use crate::profile::Name;
use ::tui::{Highlight, Panel, Region, Scene, Theme};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    text::{Line, Span, Text},
    widgets::{List, ListItem, Paragraph, Wrap},
};
use std::fmt::Write as _;

const MIN_WIDTH: u16 = 55;

const MIN_HEIGHT: u16 = 18;

const PROFILES_WIDTH: u16 = 23;

const FOOTER: &str = "↑↓/jk navigate  Tab pane  Enter connect  d disconnect  s status  v details\na add  R rename  r remove  i initialize  PgUp/PgDn activity  q quit (keeps tunnel)";

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    let area = frame.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        frame.render_widget(
            Paragraph::new(
                "Enlarge the terminal to at least 55 x 18.\nq: quit",
            ),
            area,
        );
        return;
    }
    let [header, body, activity, footer] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(5),
        Constraint::Length((area.height / 4).clamp(5, 10)),
        Constraint::Length(if area.width < 90 { 5 } else { 3 }),
    ])
    .areas(area);
    frame.render_widget(_header(state, theme), header);
    _body(
        frame,
        Region {
            area: body,
            state: &mut *state,
            theme,
        },
    );
    frame.render_widget(_activity(state, theme), activity);
    frame.render_widget(
        Paragraph::new(FOOTER).wrap(Wrap { trim: false }),
        footer,
    );
    if let Some(form) = &state.form {
        popup::draw(frame, Scene { state: form, theme });
    }
}

fn _header(state: &State, theme: Theme) -> Paragraph<'static> {
    let headline = state.task.as_ref().map_or_else(
        || _connection(state).to_owned(),
        |task| format!("{}...", task.label),
    );
    Paragraph::new(Line::from(vec![
        Span::styled(" VPN  ", theme.heading()),
        Span::raw(headline),
    ]))
}

fn _connection(state: &State) -> &'static str {
    if state.status_error.is_some() {
        "Status unavailable (s: retry)"
    } else if state
        .status
        .as_ref()
        .is_some_and(|status| status.profile.is_some())
    {
        "Interface up"
    } else {
        "Disconnected"
    }
}

fn _body(frame: &mut Frame<'_>, region: Region<&mut State>) {
    let Region { area, state, theme } = region;
    let [profiles, details] = Layout::horizontal([
        Constraint::Length(PROFILES_WIDTH),
        Constraint::Min(0),
    ])
    .areas(area);
    let list = _profiles(state, theme);
    frame.render_stateful_widget(
        list,
        profiles,
        &mut state.selection,
    );
    frame.render_widget(_details(state, theme), details);
}

fn _profiles(state: &State, theme: Theme) -> List<'static> {
    let active = state
        .status
        .as_ref()
        .filter(|_| state.status_error.is_none())
        .and_then(|status| status.profile.clone());
    let items: Vec<ListItem<'static>> = if state.profiles.is_empty() {
        vec![ListItem::new("No saved profiles")]
    } else {
        state
            .profiles
            .iter()
            .map(|name| _profile(name, active.as_deref()))
            .collect()
    };
    let focused = !state.details_focused;
    theme.select(Highlight {
        list: List::new(items).block(theme.panel(Panel {
            title: " Profiles ",
            focused,
        })),
        focused,
    })
}

fn _profile(name: &Name, active: Option<&str>) -> ListItem<'static> {
    let marker = if active == Some(name.as_str()) {
        "● "
    } else {
        "  "
    };
    ListItem::new(format!("{marker}{name}"))
}

fn _details(state: &State, theme: Theme) -> Paragraph<'static> {
    let mut text = _status_text(state);
    text.push('\n');
    text.push_str(&_selection_text(state));
    Paragraph::new(text)
        .scroll((state.details_scroll, 0))
        .block(theme.panel(Panel {
            title: " Status / selected profile ",
            focused: state.details_focused,
        }))
        .wrap(Wrap { trim: false })
}

fn _status_text(state: &State) -> String {
    let mut text = String::new();
    if state.status_error.is_some() {
        text.push_str("Status unavailable. See activity for the reason.\ns: authenticate and retry\n");
        if state.status.is_some() {
            text.push_str("\nLast successful observation (stale):\n");
        }
    }
    let Some(status) = &state.status else {
        return text;
    };
    text.push_str(&describe_status(status));
    if let Some(updated) = state.updated {
        let _ = write!(
            text,
            "\nObserved {}s ago",
            updated.elapsed().as_secs()
        );
    }
    text.push_str(
        "\nInterface state doesn't verify internet connectivity.\n",
    );
    text
}

fn _selection_text(state: &State) -> String {
    if !state.initialized {
        return "Profile store not initialized.\ni: initialize it with your GPG fingerprint".into();
    }
    let Some(name) = state.selected() else {
        return "a: add a WireGuard configuration".into();
    };
    let details = state
        .details
        .as_ref()
        .filter(|details| &details.name == name);
    details.map_or_else(
        || {
            format!(
                "Selected: {name}\nv: decrypt and inspect addresses, DNS and routes"
            )
        },
        |details| format!("Selected: {name}\n{}", details.lines.join("\n")),
    )
}

fn _activity(state: &State, theme: Theme) -> Paragraph<'static> {
    let lines: Vec<Line<'static>> = state
        .activity
        .iter()
        .flat_map(|entry| _entry(entry, theme))
        .collect();
    Paragraph::new(Text::from(lines))
        .block(theme.panel(Panel {
            title: " Activity (newest first) ",
            focused: false,
        }))
        .wrap(Wrap { trim: false })
        .scroll((state.scroll, 0))
}

// continuation lines of a failure chain align under the first
fn _entry(entry: &Entry, theme: Theme) -> Vec<Line<'static>> {
    let seconds = entry.elapsed.as_secs();
    let label = if entry.error { "ERROR" } else { "OK" };
    let style = theme.message(entry.error);
    let stamp =
        format!("+{:02}:{:02} {label}  ", seconds / 60, seconds % 60);
    let indent = " ".repeat(stamp.chars().count());
    let mut lines = Vec::new();
    for (index, text) in entry.text.lines().enumerate() {
        let prefix = if index == 0 { &stamp } else { &indent };
        lines.push(Line::styled(format!("{prefix}{text}"), style));
    }
    lines
}
