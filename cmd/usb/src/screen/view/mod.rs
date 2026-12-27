mod popup;

use super::state::{State, Tab};
use crate::{
    hardware::{self, icon},
    storage::{Block, Drive, Target, bytes},
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::Style,
    text::{Line, Span},
    widgets::{List, ListItem, Paragraph, Wrap},
};
use tui::{Highlight, Panel, Region, Scene, escape_control};

const STORAGE_KEYS: &str = " ↑↓ navigate  Tab switch  Enter actions  \
    b browse  m mount  u unmount  e eject  / search  q quit";
const DEVICE_KEYS: &str =
    " ↑↓ navigate  Tab switch  t list/tree  / search  q quit";

pub fn draw(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    let area = frame.area();
    if area.width < 55 || area.height < 18 {
        frame.render_widget(
            Paragraph::new(
                "Enlarge terminal to at least 55 × 18. q quits.",
            ),
            area,
        );
        return;
    }
    let [header, tabs, body, footer] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(1),
        Constraint::Min(6),
        Constraint::Length(5),
    ])
    .areas(area);
    _header(
        frame,
        &Region {
            area: header,
            state: &*state,
            theme,
        },
    );
    _tabs(
        frame,
        &Region {
            area: tabs,
            state: &*state,
            theme,
        },
    );
    _body(
        frame,
        Region {
            area: body,
            state,
            theme,
        },
    );
    _footer(
        frame,
        &Region {
            area: footer,
            state: &*state,
            theme,
        },
    );
    if state.popup.is_some() || state.busy.is_some() {
        popup::draw(frame, Scene { state, theme });
    }
}

fn _header(frame: &mut Frame<'_>, region: &Region<&State>) {
    let &Region { area, state, theme } = region;
    let devices = state.devices.iter().filter(|d| !d.root).count();
    let drives = state.storage.drives.len();
    let status = format!(
        "{devices} USB {} · {drives} {}",
        if devices == 1 { "device" } else { "devices" },
        if drives == 1 { "drive" } else { "drives" }
    );
    let color = if state.storage_ok {
        theme.success
    } else {
        theme.muted
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" USB  ", theme.heading()),
            Span::styled(status, Style::new().fg(color)),
        ])),
        area,
    );
}

fn _tabs(frame: &mut Frame<'_>, region: &Region<&State>) {
    let &Region { area, state, theme } = region;
    let tab = |name, active| {
        let style = if active {
            theme.heading()
        } else {
            theme.muted_style()
        };
        Span::styled(name, style)
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            tab(" Storage ", state.tab == Tab::Storage),
            tab(" Devices ", state.tab == Tab::Devices),
            Span::raw(format!(
                " / {}",
                escape_control(&state.search)
            )),
        ])),
        area,
    );
}

fn _footer(frame: &mut Frame<'_>, region: &Region<&State>) {
    let &Region { area, state, theme } = region;
    let [activity, keys] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(2),
    ])
    .areas(area);
    frame.render_widget(
        Paragraph::new(escape_control(&state.message))
            .wrap(Wrap { trim: false })
            .block(theme.panel(Panel {
                title: " Activity ",
                focused: false,
            })),
        activity,
    );
    let help = if state.tab == Tab::Storage {
        STORAGE_KEYS
    } else {
        DEVICE_KEYS
    };
    frame.render_widget(
        Paragraph::new(help).wrap(Wrap { trim: false }),
        keys,
    );
}

fn _body(frame: &mut Frame<'_>, region: Region<&mut State>) {
    let Region { state, theme, area } = region;
    let [left, right] = Layout::horizontal([
        Constraint::Percentage(45),
        Constraint::Percentage(55),
    ])
    .areas(area);
    let scene = Scene {
        state: &*state,
        theme,
    };
    let (rows, detail, title) = if state.tab == Tab::Storage {
        (_storage(scene), _storage_detail(state), " Storage ")
    } else if state.tree {
        (_devices(scene), _device_detail(state), " USB topology ")
    } else {
        (_devices(scene), _device_detail(state), " Devices ")
    };
    frame.render_stateful_widget(
        theme.select(Highlight {
            list: List::new(rows).block(theme.panel(Panel {
                title,
                focused: true,
            })),
            focused: true,
        }),
        left,
        &mut state.cursor,
    );
    let lines: Vec<_> = detail
        .into_iter()
        .map(|line| Line::raw(escape_control(&line)))
        .collect();
    frame.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }).block(
            theme.panel(Panel {
                title: " Details ",
                focused: false,
            }),
        ),
        right,
    );
}

fn _storage(scene: Scene<&State>) -> Vec<ListItem<'static>> {
    let state = scene.state;
    state
        .rows()
        .into_iter()
        .filter_map(|row| match row {
            Target::Drive(path) => {
                state.storage.drive(&path).ok().map(|drive| {
                    _drive_row(
                        Scene {
                            state: drive,
                            theme: scene.theme,
                        },
                        state.icons,
                    )
                })
            }
            Target::Volume(path) => {
                state.storage.volume(&path).ok().map(|block| {
                    _volume_row(Scene {
                        state: block,
                        theme: scene.theme,
                    })
                })
            }
        })
        .collect()
}

fn _drive_row(
    scene: Scene<&Drive>,
    icons: bool,
) -> ListItem<'static> {
    let Scene {
        state: drive,
        theme,
    } = scene;
    ListItem::new(Line::from(vec![
        Span::styled(
            icon::prefix(icon::DRIVE, icons),
            theme.heading(),
        ),
        Span::raw(escape_control(&drive.name)),
        Span::styled(
            format!("  {}", bytes(drive.block.size)),
            theme.muted_style(),
        ),
    ]))
}

fn _volume_row(scene: Scene<&Block>) -> ListItem<'static> {
    let Scene {
        state: block,
        theme,
    } = scene;
    let (marker, color) = if block.mounts.is_empty() {
        ("  └─ ○ ", theme.muted)
    } else {
        ("  └─ ● ", theme.success)
    };
    ListItem::new(Line::from(vec![
        Span::styled(marker, Style::new().fg(color)),
        Span::raw(escape_control(&block.name())),
        Span::styled(
            format!("  {}", block.filesystem),
            theme.muted_style(),
        ),
    ]))
}

fn _storage_detail(state: &State) -> Vec<String> {
    match state.selected() {
        Some(Target::Drive(path)) => state
            .storage
            .drive(&path)
            .map_or_else(|_| vec![], _drive_detail),
        Some(Target::Volume(path)) => state
            .storage
            .volume(&path)
            .map_or_else(|_| vec![], Block::details),
        None if state.storage_ok => {
            vec!["No USB storage connected".into()]
        }
        None => vec![
            "UDisks2 unavailable".into(),
            "Hardware inspection is available under Devices.".into(),
        ],
    }
}

fn _drive_detail(drive: &Drive) -> Vec<String> {
    let mut lines = vec![
        drive.name.clone(),
        format!("Device        {}", drive.block.device.display()),
        format!("Capacity      {}", bytes(drive.block.size)),
        format!("Vendor        {}", drive.vendor),
        format!("Serial        {}", drive.serial),
        format!("Table         {}", drive.table),
        format!("Partitions    {}", drive.volumes.len()),
        String::new(),
    ];
    lines.extend(drive.volumes.iter().map(_volume_line));
    lines
}

fn _volume_line(block: &Block) -> String {
    format!(
        "{}  {}  {}",
        block.name(),
        block.filesystem,
        bytes(block.size)
    )
}

fn _devices(scene: Scene<&State>) -> Vec<ListItem<'static>> {
    let Scene { state, theme } = scene;
    state
        .visible_devices()
        .into_iter()
        .map(|device| {
            if state.tree {
                let label = hardware::tree_label(device, state.icons);
                return ListItem::new(escape_control(&label));
            }
            ListItem::new(Line::from(vec![
                Span::styled(
                    icon::prefix(device.icon(), state.icons),
                    theme.heading(),
                ),
                Span::raw(escape_control(&device.name)),
                Span::styled(
                    format!("  {} Mb/s", device.speed),
                    theme.muted_style(),
                ),
            ]))
        })
        .collect()
}

fn _device_detail(state: &State) -> Vec<String> {
    state.selected_device().map_or_else(
        || vec!["No USB devices connected".into()],
        hardware::Device::details,
    )
}

#[cfg(test)]
#[path = "../../../tests/unit/screen.rs"]
mod tests;
