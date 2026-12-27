use super::{Details, Screen, Tab, dialog};
use crate::{info::Field, kind::signal, model::Device};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{List, ListItem, Paragraph, Wrap},
};
use tui::{Highlight, Panel, Region, Scene, Theme, escape_control};

const HELP: &str = "↑↓ Navigate  Tab Switch  Enter Connect/disconnect  \
    r Scan  p Power\na Adapter  i Info  e Rename  t Trust  b Block  \
    f Forget  Esc Cancel  q Quit";
const WIDE: u16 = 72;

pub(super) fn render(
    frame: &mut Frame<'_>,
    scene: Scene<&mut Screen>,
) {
    let Scene { state, theme } = scene;
    let [header, body, status, help] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(2),
    ])
    .areas(frame.area());
    frame.render_widget(Paragraph::new(_tabs(state, theme)), header);
    let [list, details] = _split(body);
    _list(
        frame,
        Region {
            area: list,
            state: &mut *state,
            theme,
        },
    );
    _details(
        frame,
        &Region {
            area: details,
            state: &*state,
            theme,
        },
    );
    let style = if state._error {
        Style::new().fg(theme.error)
    } else {
        theme.muted_style()
    };
    let message = escape_control(&state._status);
    frame.render_widget(Paragraph::new(message).style(style), status);
    let keys = Paragraph::new(HELP).style(theme.muted_style());
    frame.render_widget(keys, help);
    dialog::render(
        frame,
        Scene {
            state: &*state,
            theme,
        },
    );
}

fn _tabs(state: &Screen, theme: Theme) -> Line<'static> {
    let adapter = state._adapter();
    let power = adapter.map_or("No adapter", |a| {
        if a.powered { "On" } else { "Off" }
    });
    let name = adapter.map_or(String::new(), |a| {
        format!("  {}", escape_control(&a.name))
    });
    let color = if adapter.is_some_and(|a| a.powered) {
        theme.success
    } else {
        theme.muted
    };
    let tab = |tab: Tab| {
        if state._tab == tab {
            theme.heading()
        } else {
            theme.muted_style()
        }
    };
    Line::from(vec![
        Span::styled(" Bluetooth ", theme.heading()),
        Span::styled(
            format!("{power}{name}"),
            Style::new().fg(color),
        ),
        Span::raw("   "),
        Span::styled(" Devices ", tab(Tab::Devices)),
        Span::styled(" Saved ", tab(Tab::Saved)),
    ])
}

// wide terminals put the details beside the list, narrow ones below it
fn _split(body: Rect) -> [Rect; 2] {
    if body.width >= WIDE {
        Layout::horizontal([
            Constraint::Percentage(52),
            Constraint::Percentage(48),
        ])
        .areas(body)
    } else {
        Layout::vertical([
            Constraint::Percentage(50),
            Constraint::Percentage(50),
        ])
        .areas(body)
    }
}

fn _list(frame: &mut Frame<'_>, region: Region<&mut Screen>) {
    let Region { area, state, theme } = region;
    let rows = state._rows();
    let items = _items(
        &rows,
        Scene {
            state: state._tab,
            theme,
        },
    );
    let title = if state._tab == Tab::Devices {
        "Devices"
    } else {
        "Saved devices"
    };
    let panel = theme.panel(Panel {
        title,
        focused: true,
    });
    if rows.is_empty() {
        let empty = Paragraph::new(_empty(state)).block(panel);
        frame.render_widget(empty, area);
        return;
    }
    frame.render_stateful_widget(
        theme.select(Highlight {
            list: List::new(items).block(panel),
            focused: true,
        }),
        area,
        &mut state._list,
    );
}

fn _empty(state: &Screen) -> &'static str {
    match state._adapter() {
        None => "No Bluetooth adapter",
        Some(adapter) if !adapter.powered => "Bluetooth is off",
        Some(_) if matches!(state._tab, Tab::Saved) => {
            "No saved devices"
        }
        Some(_) => "No devices found. Press r to scan.",
    }
}

// the devices tab groups rows under a heading whenever the connected
// state changes, and the rows arrive sorted connected first
pub(super) fn _items(
    rows: &[&Device],
    scene: Scene<Tab>,
) -> Vec<ListItem<'static>> {
    let Scene { state: tab, theme } = scene;
    let mut previous = None;
    let mut items = Vec::new();
    for device in rows {
        let mut lines = Vec::new();
        if tab == Tab::Devices && previous != Some(device.connected) {
            lines.push(Line::styled(_group(device), theme.heading()));
            previous = Some(device.connected);
        }
        lines.push(Line::raw(_label(device, tab)));
        let state = format!("   {}", device.state());
        lines.push(Line::styled(state, theme.muted_style()));
        items.push(ListItem::new(lines));
    }
    items
}

const fn _group(device: &Device) -> &'static str {
    if device.connected {
        "Connected"
    } else {
        "Nearby devices"
    }
}

// connected devices show their battery and nearby ones their signal
fn _label(device: &Device, tab: Tab) -> String {
    let name = format!(
        "{} {}",
        device.kind.icon(),
        escape_control(&device.name)
    );
    let extra = if device.connected {
        device.battery.map(|battery| format!("{battery}%"))
    } else if tab == Tab::Devices {
        device.rssi.map(|rssi| signal(rssi).to_owned())
    } else {
        None
    };
    match extra {
        Some(extra) => format!("{name}  {extra}"),
        None => name,
    }
}

fn _details(frame: &mut Frame<'_>, region: &Region<&Screen>) {
    let Region { area, state, theme } = *region;
    let panel = theme.panel(Panel {
        title: "Details",
        focused: false,
    });
    frame.render_widget(
        Paragraph::new(_lines(state, theme))
            .wrap(Wrap { trim: false })
            .block(panel),
        area,
    );
}

// read information only shows while its device is still selected
fn _lines(state: &Screen, theme: Theme) -> Vec<Line<'static>> {
    let Some(device) = state._selected() else {
        return vec![Line::styled(
            "Select a device",
            theme.muted_style(),
        )];
    };
    let name = escape_control(&device.name);
    let mut lines = vec![Line::styled(name, theme.heading())];
    lines.extend(_device_lines(device).into_iter().map(Line::raw));
    if let Some(details) = &state._info
        && details.path == device.target.path
    {
        lines.extend(_info_lines(details));
    }
    let hint = "i  Read device information";
    lines.push(Line::styled(hint, theme.muted_style()));
    lines
}

fn _info_lines(details: &Details) -> Vec<Line<'static>> {
    let fields = details.info.fields.iter().map(|field| {
        let Field { label, value } = field;
        Line::raw(format!("{label}: {}", escape_control(value)))
    });
    let missing = details
        .info
        .unavailable
        .iter()
        .map(|label| Line::raw(format!("{label}: unavailable")));
    fields.chain(missing).collect()
}

fn _device_lines(device: &Device) -> Vec<String> {
    let mut lines = vec![
        device.kind.label().into(),
        format!(
            "Address: {}",
            escape_control(&device.target.address)
        ),
        format!("Status: {}", device.state()),
        format!("Paired: {}", _yes(device.paired)),
        format!("Trusted: {}", _yes(device.security.trusted)),
        format!("Blocked: {}", _yes(device.security.blocked)),
    ];
    if let Some(battery) = device.battery {
        lines.push(format!("Battery: {battery}%"));
    }
    lines
}

pub(super) const fn _yes(value: bool) -> &'static str {
    if value { "Yes" } else { "No" }
}
