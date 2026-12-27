use super::{
    MIN_HEIGHT, MIN_WIDTH, lists, popup,
    state::{Observed, State, Tab},
};
use crate::readout;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};
use tui::{Panel, Scene, Theme, escape_control};

struct Region<'a> {
    state: &'a mut State,
    area: Rect,
}

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    let area = frame.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        let notice = format!(
            "Enlarge terminal to at least {MIN_WIDTH} × {MIN_HEIGHT}.\nq quits"
        );
        frame.render_widget(
            Paragraph::new(notice).wrap(Wrap { trim: false }),
            area,
        );
        return;
    }
    let [header, tabs, body, log, footer] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(1),
        Constraint::Min(5),
        Constraint::Length(area.height.div_euclid(5).clamp(4, 7)),
        Constraint::Length(if area.width < 90 { 4 } else { 3 }),
    ])
    .areas(area);
    frame.render_widget(_header(state, theme), header);
    frame.render_widget(_tabs(state, theme), tabs);
    let region = Region {
        state: &mut *state,
        area: body,
    };
    _body(
        frame,
        Scene {
            state: region,
            theme,
        },
    );
    frame.render_widget(_activity(state, theme), log);
    frame.render_widget(
        Paragraph::new(_keys(state)).wrap(Wrap { trim: false }),
        footer,
    );
    _overlay(frame, Scene { state, theme });
}

fn _body(frame: &mut Frame<'_>, scene: Scene<Region<'_>>) {
    let Scene {
        state: Region { state, area },
        theme,
    } = scene;
    let [left, right] = Layout::horizontal([
        Constraint::Percentage(43),
        Constraint::Percentage(57),
    ])
    .areas(area);
    match state.tab {
        Tab::Networks => {
            let list = lists::networks(state, theme);
            frame.render_stateful_widget(
                list,
                left,
                &mut state.networks,
            );
        }
        Tab::Saved => {
            let list = lists::saved(state, theme);
            frame.render_stateful_widget(
                list,
                left,
                &mut state.saved,
            );
        }
        Tab::Devices => {
            let list = lists::devices(state, theme);
            frame.render_stateful_widget(
                list,
                left,
                &mut state.devices,
            );
        }
    }
    let panel = theme.panel(Panel {
        title: " Connection / details ",
        focused: false,
    });
    frame.render_widget(
        Paragraph::new(_details(state))
            .block(panel)
            .wrap(Wrap { trim: false }),
        right,
    );
}

fn _overlay(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    let Some(popup) = &state.popup else {
        return;
    };
    let error = state
        .activity
        .front()
        .filter(|entry| entry.error)
        .map(|entry| entry.text.as_str());
    let view = popup::PopupView { popup, error };
    popup::draw(frame, Scene { state: view, theme });
}

fn _header(state: &State, theme: Theme) -> Paragraph<'static> {
    let device = state.device();
    let status = match (state.busy, &state.stale, device) {
        (Some(label), _, _) => format!("{label}..."),
        (_, Some(_), _) => "Wi-Fi readings unavailable".into(),
        (_, _, Some(device)) => format!(
            "{}  {}  {}",
            escape_control(&device.name),
            if device.powered {
                "● powered on"
            } else {
                "○ powered off"
            },
            state.snapshot.link(device).map_or_else(
                || "unavailable".into(),
                |link| escape_control(link.state.as_str())
            ),
        ),
        (_, _, None) if state.observed.is_none() => {
            "Reading Wi-Fi...".into()
        }
        _ => "No selected wireless interface (a: select)".into(),
    };
    let color = if state.stale.is_some() {
        theme.error
    } else if device.is_some_and(|device| device.powered) {
        theme.success
    } else {
        theme.muted
    };
    Paragraph::new(Line::from(vec![
        Span::styled(" NET  ", theme.heading()),
        Span::styled(status, Style::new().fg(color)),
    ]))
}

fn _tabs(state: &State, theme: Theme) -> Paragraph<'static> {
    let spans = [
        (Tab::Networks, " Networks "),
        (Tab::Saved, " Saved "),
        (Tab::Devices, " Devices "),
    ]
    .into_iter()
    .map(|(tab, name)| {
        Span::styled(
            name,
            if tab == state.tab {
                theme.heading().add_modifier(Modifier::UNDERLINED)
            } else {
                theme.muted_style()
            },
        )
    })
    .collect::<Vec<_>>();
    Paragraph::new(Line::from(spans))
}

fn _details(state: &State) -> String {
    if let Some(error) = &state.stale {
        return format!("STALE · {}", escape_control(error));
    }
    if state.tab == Tab::Devices {
        return _device(state);
    }
    let Some(device) = state.device() else {
        return "No wireless interface selected".into();
    };
    if state.tab == Tab::Saved {
        return state.known().map_or_else(
            || "No saved profile selected".into(),
            readout::known,
        );
    }
    let mut text = readout::compact(&state.snapshot, device);
    if let Some(network) =
        state.network().filter(|network| !network.connected)
    {
        text.push_str("\n\n");
        text.push_str(&readout::network(network));
    }
    text
}

// the network's own notes follow the selected device
fn _device(state: &State) -> String {
    let mut sections: Vec<String> = match state.selected_peer() {
        Some(Observed::Peer(peer)) => vec![readout::peer(peer)],
        Some(Observed::Advertised(device)) => {
            let mut lines = vec![escape_control(&device.hostname)];
            lines.extend(
                device.addresses.iter().map(ToString::to_string),
            );
            vec![lines.join("\n")]
        }
        None => Vec::new(),
    };
    if let Some(link) = state.connected_link() {
        sections.extend(readout::notes(link));
    }
    sections.join("\n\n")
}

fn _activity(state: &State, theme: Theme) -> Paragraph<'static> {
    let lines = state
        .activity
        .iter()
        .map(|entry| {
            let color = if entry.error {
                theme.error
            } else {
                theme.muted
            };
            Line::styled(
                format!(
                    "+{:02}:{:02} {}  {}",
                    entry.seconds / 60,
                    entry.seconds % 60,
                    if entry.error { "ERR" } else { "INF" },
                    entry.text
                ),
                Style::new().fg(color),
            )
        })
        .collect::<Vec<_>>();
    Paragraph::new(lines)
        .block(theme.panel(Panel {
            title: " Activity ",
            focused: false,
        }))
        .wrap(Wrap { trim: false })
}

const fn _keys(state: &State) -> &'static str {
    if state.busy.is_some() {
        return if state.cancelable {
            "Esc cancel  Tab/←→ tabs  q quit"
        } else {
            "Tab/←→ tabs  q quit"
        };
    }
    match state.tab {
        Tab::Networks => concat!(
            "↑↓/jk navigate  Enter connect  r scan  d disconnect  ",
            "p power  h hidden  c QR\n",
            "Tab/←→ tabs  f forget  a adapter  s refresh  Esc back",
        ),
        Tab::Saved => concat!(
            "↑↓/jk navigate  Enter connect  d disconnect  c QR  ",
            "t autoconnect  f forget\n",
            "Tab/←→ tabs  r scan  a adapter  s refresh  Esc back",
        ),
        Tab::Devices => {
            "↑↓/jk select  Tab/←→ tabs  a adapter  s refresh  Esc back"
        }
    }
}
