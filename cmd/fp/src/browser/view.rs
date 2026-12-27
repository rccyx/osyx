use super::{Hit, hands, state::State};
use crate::reader::Progress;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Gauge, Paragraph, Wrap},
};
use std::time::Duration;
use tui::Theme;

#[derive(Clone, Copy)]
pub(super) struct Screen<'a> {
    pub state: &'a State,
    pub auth: &'a [String],
    pub theme: Theme,
    pub busy: bool,
    pub elapsed: Duration,
}

#[derive(Clone, Copy)]
struct Details<'a, 'screen> {
    area: Rect,
    screen: &'a Screen<'screen>,
}

#[derive(Clone, Copy)]
struct ScanView {
    area: Rect,
    progress: Progress,
}

const KEYS: &str = "←→ / click select   Space queue   Enter enroll   \
    v verify   a any   Backspace / Del remove   [ ] reader   \
    Tab auth   r refresh";

pub(super) fn draw(
    frame: &mut Frame<'_>,
    screen: Screen<'_>,
) -> Vec<Hit> {
    let [header, reader, body, detail, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(4),
        Constraint::Length(2),
    ])
    .areas(frame.area());
    let theme = screen.theme;
    let state = screen.state;
    let tabs = if state.auth {
        "Fingers   [Authentication]"
    } else {
        "[Fingers]   Authentication"
    };
    frame.render_widget(
        Line::from(vec![
            Span::styled(" FP  ", theme.heading()),
            Span::raw(tabs),
        ]),
        header,
    );
    frame.render_widget(Line::raw(_reader_status(state)), reader);

    let hits = if state.auth {
        frame.render_widget(
            Paragraph::new(screen.auth.join("\n"))
                .block(theme.panel(::tui::Panel {
                    title: " Authentication · read only ",
                    focused: true,
                }))
                .wrap(Wrap { trim: false }),
            body,
        );
        Vec::new()
    } else {
        hands::draw(
            frame,
            hands::HandMap {
                area: body,
                state,
                theme,
                elapsed: screen.elapsed,
            },
        )
    };
    _details(
        frame,
        Details {
            area: detail,
            screen: &screen,
        },
    );
    frame.render_widget(
        Paragraph::new(_help(&screen)).wrap(Wrap { trim: true }),
        footer,
    );
    hits
}

fn _reader_status(state: &State) -> String {
    let Some(reader) = state.reader() else {
        return "No reader selected".into();
    };
    let name = tui::escape_control(&reader.name);
    if let Err(error) = &reader.enrolled {
        return format!(
            "{name} · enrolled fingers unavailable · {}",
            tui::escape_control(&tui::error_chain(error))
        );
    }
    format!(
        "{name} · {} · reader {} of {}",
        reader.scan,
        state.device.saturating_add(1),
        state.readers.len()
    )
}

fn _details(frame: &mut Frame<'_>, details: Details<'_, '_>) {
    let Details { area, screen } = details;
    let Screen { state, theme, .. } = *screen;
    if let Some(progress) = state.progress {
        return _scan(frame, ScanView { area, progress });
    }
    if let Some(finger) = state.review
        && let Some(reader) = state.reader()
    {
        let text = format!(
            "Remove {finger} from {}?\n\
             This deletes the enrolled print for your account.",
            tui::escape_control(&reader.name)
        );
        frame.render_widget(
            Paragraph::new(text)
                .style(theme.message(true))
                .wrap(Wrap { trim: false }),
            area,
        );
        return;
    }
    let selection = if state.auth {
        String::new()
    } else {
        _selection(state)
    };
    frame.render_widget(
        Paragraph::new(format!(
            "{selection}{}",
            tui::escape_control(&state.status)
        ))
        .style(theme.message(state.error))
        .wrap(Wrap { trim: false }),
        area,
    );
}

fn _scan(frame: &mut Frame<'_>, view: ScanView) {
    let ScanView { area, progress } = view;
    let [title, meter, instruction] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
    ])
    .areas(area);
    let finger = progress.finger.map_or_else(
        || "any enrolled finger".into(),
        |finger| finger.to_string(),
    );
    frame.render_widget(
        Line::raw(format!("{} · {finger}", progress.activity)),
        title,
    );
    if let Some(stages) = progress.stages {
        let value = f64::from(progress.accepted.min(stages))
            / f64::from(stages);
        frame.render_widget(
            Gauge::default()
                .gauge_style(Style::new().fg(Color::Yellow))
                .ratio(value)
                .label(format!(
                    "{}/{} scans accepted",
                    progress.accepted, stages
                )),
            meter,
        );
    } else if progress.accepted != 0 {
        frame.render_widget(
            Line::raw(format!(
                "{} scans accepted",
                progress.accepted
            )),
            meter,
        );
    }
    frame.render_widget(
        Paragraph::new(progress.prompt.text())
            .wrap(Wrap { trim: false }),
        instruction,
    );
}

fn _selection(state: &State) -> String {
    let finger = state.finger();
    let status = match state.enrolled(finger) {
        Some(true) => "Enrolled",
        Some(false) => "Empty",
        None => "Unavailable",
    };
    let count = state.queue.entries().len();
    let queued = if count == 0 {
        String::new()
    } else {
        format!(" · {count} queued")
    };
    format!(
        "{finger} · {status}{queued}\n○ Empty   ● Enrolled   ◇ Queued\n"
    )
}

const fn _help(screen: &Screen<'_>) -> &'static str {
    if screen.busy {
        "Esc cancel   q quit after cleanup"
    } else if screen.state.review.is_some() {
        "Enter remove   Esc cancel"
    } else if screen.state.auth {
        "Tab fingers   q quit"
    } else {
        KEYS
    }
}
