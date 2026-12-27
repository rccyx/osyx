use super::{popup, readout, state::State};
use crate::scan::{self, Tree};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{Gauge, Paragraph, Wrap},
};
use tui::{Panel, Scene, Theme};

mod listing;

struct Pane<'a, S> {
    _area: Rect,
    _state: S,
    _tree: &'a Tree,
    _theme: Theme,
}

const SMALL: &str =
    "disk needs a terminal of at least 80 × 26. q to quit.";

const KEYS: &str = "\
↑↓ select  → open  ← parent  Tab focus  / search  l largest  a sizes
m mounts  g path  r rescan  x cancel  e errors  ? help  q quit";

const DRIVE: &str =
    " Drive / SMART   i details   h authorize   [ ] drive";

pub fn draw(frame: &mut Frame, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    if frame.area().width < 80 || frame.area().height < 26 {
        frame.render_widget(Paragraph::new(SMALL), frame.area());
        return;
    }
    let [heading, capacity, browser, drive, message, keys] =
        Layout::vertical([
            Constraint::Length(2),
            Constraint::Length(5),
            Constraint::Min(8),
            Constraint::Length(6),
            Constraint::Length(2),
            Constraint::Length(2),
        ])
        .areas(frame.area());
    let shared = state.browser.shared();
    let tree = scan::lock(&shared);
    _heading(
        frame,
        &Pane {
            _area: heading,
            _state: &*state,
            _tree: &tree,
            _theme: theme,
        },
    );
    _capacity(
        frame,
        &Pane {
            _area: capacity,
            _state: &*state,
            _tree: &tree,
            _theme: theme,
        },
    );
    listing::draw(
        frame,
        Pane {
            _area: browser,
            _state: &mut *state,
            _tree: &tree,
            _theme: theme,
        },
    );
    drop(tree);
    let panel = theme.panel(Panel {
        title: DRIVE,
        focused: false,
    });
    frame.render_widget(
        Paragraph::new(readout::summary(state))
            .block(panel)
            .wrap(Wrap { trim: false }),
        drive,
    );
    frame.render_widget(_message(state, theme), message);
    frame.render_widget(Paragraph::new(KEYS), keys);
    popup::draw(frame, Scene { state, theme });
}

fn _heading(frame: &mut Frame, pane: &Pane<'_, &State>) {
    let Pane {
        _area: area,
        _state: state,
        _tree: tree,
        _theme: theme,
    } = pane;
    let progress = if state.scan.is_some() {
        "scanning · partial"
    } else if state.cancelled {
        "cancelled · partial"
    } else if state.scan_errors > 0 || state.unreadable > 0 {
        "finished · incomplete"
    } else {
        "ready"
    };
    let unreadable = if state.unreadable > 0 {
        format!("    {} unreadable (e)", state.unreadable)
    } else {
        String::new()
    };
    let entries = tree.count().saturating_sub(1);
    let text = format!(
        "DISK  read-only    {progress}    {entries} entries{unreadable}"
    );
    frame.render_widget(
        Paragraph::new(text)
            .style(Style::default().fg(theme.accent())),
        *area,
    );
}

fn _message(state: &State, theme: Theme) -> Paragraph<'static> {
    let (text, color) = if state.browser.editing {
        let query = tui::escape_control(&state.browser.query);
        (format!("/{query}▏"), theme.accent())
    } else {
        (tui::escape_control(&state.message), Color::Yellow)
    };
    Paragraph::new(text).style(Style::default().fg(color))
}

// both bars stay empty, text drawn over a filled bar can't be read
fn _capacity(frame: &mut Frame, pane: &Pane<'_, &State>) {
    let Pane {
        _area: area,
        _state: state,
        _theme: theme,
        ..
    } = pane;
    let title = state.space.as_ref().map_or_else(
        || " Filesystem capacity".to_owned(),
        |space| {
            let used = readout::percent(space.used, space.total);
            format!(" Filesystem capacity ({used}%)")
        },
    );
    let block = theme.panel(Panel {
        title: &title,
        focused: false,
    });
    let inner = block.inner(*area);
    frame.render_widget(block, *area);
    let Some(space) = &state.space else {
        frame.render_widget(
            Paragraph::new("Reading filesystem capacity…"),
            inner,
        );
        return;
    };
    let [used, totals, scanned] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(inner);
    frame.render_widget(
        Gauge::default()
            .percent(readout::percent(space.used, space.total))
            .label("")
            .gauge_style(Style::default().fg(theme.accent())),
        used,
    );
    frame.render_widget(
        Paragraph::new(format!(
            "Total {}  Used {}  Available {}  Reserved {}",
            readout::bytes(space.total),
            readout::bytes(space.used),
            readout::bytes(space.available),
            readout::bytes(space.reserved)
        )),
        totals,
    );
    _scanned(
        frame,
        &Pane {
            _area: scanned,
            ..*pane
        },
    );
}

// the bar compares what this scan found against everything used on
// the filesystem, so a scan below the mount root never fills it
fn _scanned(frame: &mut Frame, pane: &Pane<'_, &State>) {
    let Pane {
        _area: area,
        _state: state,
        _tree: tree,
        _theme: theme,
    } = pane;
    let used = state.space.as_ref().map_or(0, |space| space.used);
    let found = tree.node(0).map_or(0, |root| root.allocated);
    let rate = format!(" {} entries/s", _rate(pane));
    let width =
        u16::try_from(rate.chars().count()).unwrap_or(u16::MAX);
    let [bar, label] = Layout::horizontal([
        Constraint::Min(1),
        Constraint::Length(width),
    ])
    .areas(*area);
    frame.render_widget(
        Gauge::default()
            .percent(readout::percent(found, used))
            .label("")
            .gauge_style(Style::default().fg(theme.success)),
        bar,
    );
    frame.render_widget(Paragraph::new(rate), label);
}

fn _rate(pane: &Pane<'_, &State>) -> u64 {
    let Pane {
        _state: state,
        _tree: tree,
        ..
    } = pane;
    let entries = tree.count().saturating_sub(1);
    let elapsed = state
        .progress
        .finished
        .unwrap_or_else(|| state.progress.started.elapsed());
    let millis =
        u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
    u64::try_from(entries)
        .unwrap_or(u64::MAX)
        .saturating_mul(1000)
        .checked_div(millis)
        .unwrap_or(0)
}
