use super::App;
use proc::Process;
use ratatui::{Frame, widgets::Paragraph};
use tui::{Scene, escape_control};

mod confirmation;
mod details;
mod list;

const SMALL: &str = "proc · enlarge the terminal";
const NONE: &str = "—";
const UNITS: [(&str, u64); 3] =
    [("GiB", 1_073_741_824), ("MiB", 1_048_576), ("KiB", 1024)];

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&mut App>) {
    let Scene { state: app, theme } = scene;
    let area = frame.area();
    if area.width < 64 || area.height < 12 {
        frame.render_widget(Paragraph::new(SMALL), area);
        return;
    }
    if app.inspected.is_some() {
        details::draw(frame, Scene { state: app, theme });
    } else {
        list::draw(frame, Scene { state: app, theme });
    }
    if app.pending.is_some() {
        confirmation::draw(frame, Scene { state: app, theme });
    }
}

// shares arrive in hundredths of a percent
fn _percent(value: Option<u64>) -> String {
    value.map_or_else(
        || NONE.into(),
        |value| {
            format!(
                "{}.{:02}%",
                value.checked_div(100).unwrap_or(0),
                value.checked_rem(100).unwrap_or(0)
            )
        },
    )
}

fn _bytes(value: Option<u64>) -> String {
    let Some(value) = value else {
        return NONE.into();
    };
    let Some((unit, divisor)) =
        UNITS.into_iter().find(|(_, divisor)| value >= *divisor)
    else {
        return format!("{value} B");
    };
    let tenths = u128::from(value)
        .saturating_mul(10)
        .checked_div(u128::from(divisor))
        .unwrap_or(0);
    format!(
        "{}.{:01} {unit}",
        tenths.checked_div(10).unwrap_or(0),
        tenths.checked_rem(10).unwrap_or(0)
    )
}

fn _age(seconds: u64) -> String {
    let days = seconds.checked_div(86400).unwrap_or(0);
    let hours = seconds
        .checked_div(3600)
        .unwrap_or(0)
        .checked_rem(24)
        .unwrap_or(0);
    let minutes = seconds
        .checked_div(60)
        .unwrap_or(0)
        .checked_rem(60)
        .unwrap_or(0);
    let seconds = seconds.checked_rem(60).unwrap_or(0);
    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m {seconds}s")
    } else {
        format!("{minutes}m {seconds}s")
    }
}

fn _name(process: &Process) -> String {
    escape_control(&process.name)
}
