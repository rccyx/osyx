use super::{Dialog, Screen, draw::_yes};
use crate::{agent::Prompt, model::Adapter};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    widgets::{Clear, Paragraph, Wrap},
};
use tui::{Panel, Scene, escape_control};

const HEIGHT: u16 = 12;
const WIDTH: u16 = 56;
const FORGET_KEYS: &str = "y  Forget     n/Esc  Cancel";
const RENAME_KEYS: &str = "Enter  Save     Esc  Cancel\n\
    Empty name restores the original alias.";

pub(super) fn render(frame: &mut Frame<'_>, scene: Scene<&Screen>) {
    let Scene { state, theme } = scene;
    let Some(dialog) = &state._dialog else {
        return;
    };
    let area = _center(frame.area());
    let panel = theme.panel(Panel {
        title: _title(dialog),
        focused: true,
    });
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(_text(state, dialog))
            .wrap(Wrap { trim: false })
            .block(panel),
        area,
    );
}

const fn _title(dialog: &Dialog) -> &'static str {
    match dialog {
        Dialog::Settings => "Adapter settings",
        Dialog::Forget { .. } => "Forget device",
        Dialog::Rename { .. } => "Rename device",
        Dialog::Pair { .. } => "Pairing",
    }
}

fn _text(screen: &Screen, dialog: &Dialog) -> String {
    match dialog {
        Dialog::Settings => screen
            ._adapter()
            .map_or_else(|| "No Bluetooth adapter".into(), _settings),
        Dialog::Forget { name, .. } => format!(
            "Remove {} and its pairing?\n\n{FORGET_KEYS}",
            escape_control(name)
        ),
        Dialog::Rename { value, .. } => {
            format!("{}\n\n{RENAME_KEYS}", escape_control(value))
        }
        Dialog::Pair { prompt, value } => _pairing(prompt, value),
    }
}

fn _settings(adapter: &Adapter) -> String {
    format!(
        "{}  {}\n\na  Next adapter\np  Power: {}\n\
         d  Discoverable: {}\ni  Pairable: {}\n\nEsc  Back",
        escape_control(&adapter.name),
        escape_control(&adapter.address),
        _yes(adapter.powered),
        _yes(adapter.visibility.discoverable),
        _yes(adapter.visibility.pairable)
    )
}

fn _pairing(prompt: &Prompt, value: &str) -> String {
    let message = prompt.question.message();
    let question = if prompt.question.confirmation() {
        format!("{message}  [y/N]")
    } else {
        message
    };
    format!(
        "{}\n\n{question}\n{}\n\nEsc  Cancel",
        escape_control(&prompt.name),
        escape_control(value)
    )
}

fn _center(area: Rect) -> Rect {
    let [_, middle, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(HEIGHT.min(area.height)),
        Constraint::Fill(1),
    ])
    .areas(area);
    let [_, center, _] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(WIDTH.min(area.width)),
        Constraint::Fill(1),
    ])
    .areas(middle);
    center
}
