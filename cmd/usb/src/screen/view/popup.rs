use super::{
    super::state::{
        Action, Confirmation, FormatForm, Menu, Operation, PathForm,
        Popup, State,
    },
    picker,
};
use crate::{
    image::Progress,
    storage::{Format, bytes},
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Clear, Gauge, Paragraph, Wrap},
};
use tui::{Panel, Scene, Theme, escape_control};

struct Text {
    title: String,
    body: String,
}

struct Busy<'a> {
    label: &'a str,
    progress: Option<Progress>,
}

pub fn draw(frame: &mut Frame<'_>, scene: Scene<&State>) {
    let Scene { state, theme } = scene;
    if let Some(label) = &state.busy {
        let busy = Busy {
            label,
            progress: state.progress,
        };
        _busy(frame, Scene { state: busy, theme });
        return;
    }
    let Some(popup) = &state.popup else { return };
    let text = _text(popup, state);
    let height = text.body.lines().count().saturating_add(4);
    let area = _center(
        frame.area(),
        u16::try_from(height).unwrap_or(u16::MAX),
    );
    let lines: Vec<_> = text
        .body
        .lines()
        .map(|line| Line::raw(escape_control(line)))
        .collect();
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }).block(
            theme.panel(Panel {
                title: &text.title,
                focused: true,
            }),
        ),
        area,
    );
}

fn _busy(frame: &mut Frame<'_>, scene: Scene<Busy<'_>>) {
    let Scene { state, theme } = scene;
    let area = _center(frame.area(), 10);
    frame.render_widget(Clear, area);
    let [top, gauge, info] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(2),
        Constraint::Min(2),
    ])
    .areas(area);
    frame.render_widget(
        Paragraph::new(state.label).block(theme.panel(Panel {
            title: " USB operation ",
            focused: true,
        })),
        top,
    );
    let Some(progress) = state.progress else {
        frame.render_widget(
            Paragraph::new("Waiting for operation…"),
            info,
        );
        return;
    };
    frame.render_widget(_gauge(&progress, theme), gauge);
    frame.render_widget(Paragraph::new(_rate(&progress)), info);
}

fn _gauge(progress: &Progress, theme: Theme) -> Gauge<'static> {
    let ratio = progress
        .done
        .saturating_mul(100)
        .checked_div(progress.total)
        .unwrap_or(0)
        .min(100);
    Gauge::default()
        .gauge_style(theme.heading())
        .percent(u16::try_from(ratio).unwrap_or(0))
        .label(format!("{ratio}%"))
}

fn _rate(progress: &Progress) -> String {
    let eta = progress
        .total
        .saturating_sub(progress.done)
        .checked_div(progress.rate)
        .map_or_else(|| "-".into(), |s| format!("{s}s"));
    format!(
        "{:?}  {} / {}\n{}/s · {eta} remaining\nEsc cancel",
        progress.phase,
        bytes(progress.done),
        bytes(progress.total),
        bytes(progress.rate)
    )
}

fn _text(popup: &Popup, state: &State) -> Text {
    match popup {
        Popup::Actions(menu) => _menu(menu),
        Popup::Path(form) => _path(form, state),
        Popup::Format(form) => _format(form),
        Popup::Confirm(confirm) => _confirm(confirm),
        Popup::Search => Text {
            title: "Search".into(),
            body: format!(
                "/ {}\n\nEnter apply   Esc close",
                state.search.shown()
            ),
        },
    }
}

fn _menu(menu: &Menu) -> Text {
    let hint = menu
        .actions
        .get(menu.cursor)
        .map_or("", |action| action.hint());
    let body = menu
        .actions
        .iter()
        .enumerate()
        .map(|(i, action)| {
            format!(
                "{} {}",
                _marker(i == menu.cursor),
                action.label()
            )
        })
        .chain([
            String::new(),
            hint.into(),
            String::new(),
            "Enter select   Esc back".into(),
        ])
        .collect::<Vec<_>>()
        .join("\n");
    Text {
        title: format!(" {}", menu.target.name()),
        body,
    }
}

fn _path(form: &PathForm, state: &State) -> Text {
    let keys = if form.action == Action::Flash {
        "↑↓ choose   Tab complete   Enter select   Esc cancel"
    } else {
        "↑↓ folder   Tab open folder   Enter save   Esc cancel"
    };
    Text {
        title: form.action.label().into(),
        body: format!(
            "{} · {} · {}\n\n› {}\n\n{}\n{keys}",
            state.drive_name(&form.target),
            bytes(form.target.size),
            form.target.device.display(),
            form.picker.input.shown(),
            picker::rows(&form.picker)
        ),
    }
}

fn _format(form: &FormatForm) -> Text {
    let table = if form.prepare {
        format!(
            "\n{} Table       {:?}",
            _marker(form.field == 2),
            form.table
        )
    } else {
        String::new()
    };
    let title = if form.prepare {
        "Erase drive"
    } else {
        "Erase partition"
    };
    let label = if form.field == 1 {
        form.label.shown()
    } else {
        form.label.value().into()
    };
    Text {
        title: title.into(),
        body: format!(
            "Target: {} · {}\n\n{} Filesystem  {:?} · {}\n\
             {} Name        {label}{table}\n\n\
             ↑↓ field   ←→ change   Enter review   Esc cancel",
            form.target.device.display(),
            bytes(form.target.size),
            _marker(form.field == 0),
            form.fs,
            _works_on(form.fs),
            _marker(form.field == 1)
        ),
    }
}

fn _confirm(confirm: &Confirmation) -> Text {
    let request = &confirm.request;
    let warning = match &request.operation {
        Operation::Flash(path) => format!(
            "Flash {}\nAll existing partitions and data will be overwritten.",
            path.display()
        ),
        Operation::Format { fs, label } => format!(
            "Format as {fs:?} · {label}\nExisting files will be erased."
        ),
        Operation::Prepare { fs, table, label } => format!(
            "New {table:?} table · {fs:?} · {label}\n\
             Every partition will be replaced."
        ),
        _ => "Review operation".into(),
    };
    let name = request
        .target
        .device
        .file_name()
        .map_or_else(String::new, |n| {
            n.to_string_lossy().into_owned()
        });
    Text {
        title: "Review".into(),
        body: format!(
            "{} · {}\n{}\n\n! {warning}\n\n\
             Type {name} to confirm:\n› {}\n\nEnter confirm   Esc cancel",
            request.target.name(),
            bytes(request.target.size),
            request.target.device.display(),
            confirm.typed.shown()
        ),
    }
}

const fn _works_on(fs: Format) -> &'static str {
    match fs {
        Format::Exfat => "works on Linux, Windows and Mac",
        Format::Fat32 => "works everywhere, files up to 4 GB",
        Format::Ntfs => "made for Windows",
        Format::Ext4 => "only for Linux",
    }
}

const fn _marker(selected: bool) -> &'static str {
    if selected { "›" } else { " " }
}

fn _center(area: Rect, height: u16) -> Rect {
    let width = area.width.min(72);
    let height = area.height.min(height);
    Rect::new(
        area.x.saturating_add(area.width.saturating_sub(width) / 2),
        area.y
            .saturating_add(area.height.saturating_sub(height) / 2),
        width,
        height,
    )
}
