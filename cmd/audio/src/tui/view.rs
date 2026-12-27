use super::{
    popup,
    state::{Section, State},
};
use crate::model::{Controls, Device, Recording};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{List, ListItem, Paragraph, Wrap},
};
use tui::{Highlight, Panel, Region, Scene};

const KEYS: &str = "↑↓ select  Tab section  ←→ volume  m mute  \
    Enter choose\np ports  c profiles  t mic test  Space replay  \
    ? help  q quit";

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    let area = frame.area();
    if area.width < 60 || area.height < 20 {
        frame.render_widget(
            Paragraph::new("Enlarge terminal to 60 × 20. q: quit"),
            area,
        );
        return;
    }
    let [header, body, recording, message, footer] =
        Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(9),
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Length(3),
        ])
        .areas(area);
    frame.render_widget(
        _header(Scene {
            state: &*state,
            theme,
        }),
        header,
    );
    _sections(
        frame,
        Region {
            state: &mut *state,
            area: body,
            theme,
        },
    );
    frame.render_widget(
        Paragraph::new(_recording(state.recording)),
        recording,
    );
    frame.render_widget(
        Paragraph::new(state.message.as_str())
            .style(theme.message(state.error))
            .wrap(Wrap { trim: false }),
        message,
    );
    frame.render_widget(
        Paragraph::new(KEYS).wrap(Wrap { trim: false }),
        footer,
    );
    popup::draw(frame, Scene { state, theme });
}

fn _header(scene: Scene<&State>) -> Paragraph<'_> {
    let Scene { state, theme } = scene;
    let connection = if state.connected {
        state.snapshot.server.as_str()
    } else {
        "Disconnected · r: reconnect"
    };
    let busy = if state.busy { " · updating…" } else { "" };
    Paragraph::new(Line::from(vec![
        Span::styled(" AUDIO  ", theme.heading()),
        Span::raw(connection),
        Span::raw(busy),
    ]))
}

fn _sections(frame: &mut Frame<'_>, region: Region<&mut State>) {
    let Region { state, area, theme } = region;
    let [outputs, inputs, applications] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Fill(1),
        Constraint::Fill(1),
    ])
    .areas(area);
    let sections = [
        (Section::Outputs, outputs, " Outputs "),
        (Section::Inputs, inputs, " Inputs "),
        (Section::Applications, applications, " Applications "),
    ];
    for (section, area, title) in sections {
        let rows = match section {
            Section::Outputs => _devices(&state.snapshot.outputs),
            Section::Inputs => _devices(&state.snapshot.inputs),
            Section::Applications => _applications(state),
        };
        let focused = section == state.section;
        let list = theme.select(Highlight {
            list: List::new(rows)
                .block(theme.panel(Panel { title, focused })),
            focused,
        });
        let selection = state.selections.get_mut(section.index());
        if let Some(selection) = selection {
            frame.render_stateful_widget(list, area, selection);
        }
    }
}

fn _devices(devices: &[Device]) -> Vec<ListItem<'static>> {
    if devices.is_empty() {
        return vec![ListItem::new("  No devices")];
    }
    devices
        .iter()
        .map(|device| {
            let port = device
                .ports
                .iter()
                .find(|port| port.active)
                .map_or("", |port| port.label.as_str());
            ListItem::new(Line::from(vec![
                Span::styled(
                    if device.default { "● " } else { "  " },
                    Style::default().fg(Color::Green),
                ),
                Span::raw(format!("{}  ", device.controls.label)),
                Span::styled(
                    _volume(&device.controls),
                    _control_style(&device.controls),
                ),
                Span::styled(
                    format!("  {port}"),
                    Style::default().fg(Color::DarkGray),
                ),
            ]))
        })
        .collect()
}

fn _applications(state: &State) -> Vec<ListItem<'static>> {
    if state.snapshot.applications.is_empty() {
        return vec![ListItem::new("  No application streams")];
    }
    state
        .snapshot
        .applications
        .iter()
        .map(|app| {
            let direction = if app.controls.target.is_output() {
                "playback"
            } else {
                "capture"
            };
            ListItem::new(Line::from(vec![
                Span::raw(format!("{}  ", app.controls.label)),
                Span::styled(
                    _volume(&app.controls),
                    _control_style(&app.controls),
                ),
                Span::raw(format!(
                    "  {direction} → {}",
                    state.snapshot.destination(app)
                )),
                Span::styled(
                    if app.paused { "  paused" } else { "" },
                    Style::default().fg(Color::DarkGray),
                ),
            ]))
        })
        .collect()
}

fn _volume(controls: &Controls) -> String {
    let volume = controls.volume.map_or_else(
        || "volume unavailable".into(),
        |percent| {
            let filled =
                usize::try_from(percent.min(100) / 10).unwrap_or(0);
            format!(
                "{}{} {percent:>3}%",
                "█".repeat(filled),
                "░".repeat(10_usize.saturating_sub(filled))
            )
        },
    );
    format!("{volume}{}", if controls.muted { " muted" } else { "" })
}

fn _control_style(controls: &Controls) -> Style {
    Style::default().fg(if controls.muted {
        Color::Yellow
    } else {
        Color::Gray
    })
}

fn _recording(test: Recording) -> String {
    if test.capturing {
        let filled = usize::from(test.peak / 3_277).min(10);
        format!(
            " MIC TEST  Recording {:.1}s  {}{}  t: stop",
            test.seconds,
            "█".repeat(filled),
            "░".repeat(10_usize.saturating_sub(filled))
        )
    } else if test.playing {
        " MIC TEST  Playing…  t: stop".into()
    } else if test.seconds > 0.0 {
        format!(
            " MIC TEST  {:.1}s recorded  Space: replay  x: discard",
            test.seconds
        )
    } else {
        " t: test selected/default microphone".into()
    }
}
