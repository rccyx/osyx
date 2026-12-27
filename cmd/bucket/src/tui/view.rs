use super::{
    browser::Browser,
    state::{Side, State},
};
use crate::{remote::Entry, transfer};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{List, ListItem, Paragraph, Wrap},
};
use std::cmp::Ordering;
use tui::{Highlight, Panel, Scene, Theme};

struct Pane<'a> {
    _area: Rect,
    _browser: &'a mut Browser,
    _title: &'a str,
    _active: bool,
    _theme: Theme,
    _loading: bool,
}

const FOOTER: &str = "Tab pane  Space mark  u upload  d download  \
D whole bucket  Delete remove  x cancel
g location  / filter  m folder  B bucket  i details  ? help  q quit";

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    let area = frame.area();
    if area.width < 70 || area.height < 22 {
        frame.render_widget(
            Paragraph::new("Enlarge terminal to 70 × 22. q: quit"),
            area,
        );
        return;
    }
    let [header, panes, queue, message, footer] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(7),
        Constraint::Length(7),
        Constraint::Length(3),
        Constraint::Length(2),
    ])
    .areas(area);
    frame.render_widget(_header(state, theme), header);
    let [local, remote] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Fill(1),
    ])
    .areas(panes);
    let remote_title = if state.location.bucket.is_empty() {
        "Buckets".into()
    } else {
        state.location.uri()
    };
    _pane(
        frame,
        Pane {
            _area: local,
            _browser: &mut state.panes.local,
            _title: &state.root.display().to_string(),
            _active: state.active == Side::Local,
            _theme: theme,
            _loading: false,
        },
    );
    _pane(
        frame,
        Pane {
            _area: remote,
            _browser: &mut state.panes.remote,
            _title: &remote_title,
            _active: state.active == Side::Remote,
            _theme: theme,
            _loading: state.listing.is_some(),
        },
    );
    frame.render_widget(_queue(state, theme), queue);
    frame.render_widget(
        Paragraph::new(tui::escape_control(&state.message))
            .style(theme.message(state.error))
            .wrap(Wrap { trim: false }),
        message,
    );
    frame.render_widget(Paragraph::new(FOOTER), footer);
    super::popup::draw(frame, Scene { state, theme });
}

fn _header(state: &State, theme: Theme) -> Paragraph<'static> {
    let working = if state.busy() { " · working…" } else { "" };
    Paragraph::new(Line::from(vec![
        Span::styled(" BUCKET  ", theme.heading()),
        Span::raw(tui::escape_control(&state.remote.label)),
        Span::raw(working),
    ]))
}

fn _pane(frame: &mut Frame<'_>, pane: Pane<'_>) {
    let Pane {
        _area: area,
        _browser: browser,
        _title: title,
        _active: active,
        _theme: theme,
        _loading: loading,
    } = pane;
    let rows: Vec<_> =
        browser.visible().map(|row| _row(browser, row)).collect();
    let filter = if browser.filter.is_empty() {
        String::new()
    } else {
        format!(" · /{}", tui::escape_control(&browser.filter))
    };
    let title = format!(
        " {}{}{filter} ",
        tui::escape_control(title),
        if loading { " · loading…" } else { "" },
    );
    let widget = theme.select(Highlight {
        list: List::new(rows).block(theme.panel(Panel {
            title: &title,
            focused: active,
        })),
        focused: active,
    });
    frame.render_stateful_widget(
        widget,
        area,
        &mut browser.selection,
    );
}

fn _row(browser: &Browser, row: &Entry) -> ListItem<'static> {
    let mark = if browser.marked.entries().contains(&row.key) {
        "✓ "
    } else {
        "  "
    };
    let kind = if row.directory {
        "DIR".into()
    } else {
        transfer::human(row.size)
    };
    ListItem::new(Line::from(vec![
        Span::styled(mark, Style::default().fg(Color::Green)),
        Span::styled(
            format!("{kind:>11}  "),
            Style::default().fg(Color::DarkGray),
        ),
        Span::raw(tui::escape_control(&row.name)),
    ]))
}

fn _queue(state: &State, theme: Theme) -> Paragraph<'static> {
    let Some(task) = &state.task else {
        let finished = state
            .finished
            .as_deref()
            .unwrap_or("No transfers queued")
            .to_owned();
        return Paragraph::new(finished)
            .block(theme.panel(Panel {
                title: " Transfers ",
                focused: false,
            }))
            .wrap(Wrap { trim: false });
    };
    // a clone, so the worker isn't blocked while the frame draws
    let progress = task.progress.borrow().clone();
    let mut lines = vec![Line::from(format!(
        "{} · {} complete · {} failed",
        transfer::rate(&progress, task.started),
        progress.completed,
        progress.failed
    ))];
    let window = task
        .queue
        .iter()
        .enumerate()
        .skip(progress.index.saturating_sub(1))
        .take(4);
    for (index, name) in window {
        let failed = progress
            .errors
            .iter()
            .any(|error| error.starts_with(&format!("{name}: ")));
        let label = match (failed, index.cmp(&progress.index)) {
            (true, _) => "failed",
            (false, Ordering::Less) => "done",
            (false, Ordering::Equal) => "running",
            (false, Ordering::Greater) => "queued",
        };
        lines.push(Line::from(format!(
            "{label:>7}  {}",
            tui::escape_control(name)
        )));
    }
    Paragraph::new(lines).block(theme.panel(Panel {
        title: " Transfers · x cancel ",
        focused: false,
    }))
}
