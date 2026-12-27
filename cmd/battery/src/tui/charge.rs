use crate::power::{Battery, Status};
use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

#[derive(Clone, Copy)]
pub(super) struct Charge<'a> {
    pub battery: &'a Battery,
    pub tick: u16,
    pub width: u16,
    pub stale: bool,
    pub accent: Color,
}

#[derive(Clone, Copy)]
struct Meter {
    width: u16,
    color: Color,
}

pub(super) fn lines(charge: Charge<'_>) -> Vec<Line<'static>> {
    let width = charge.width.saturating_sub(10).clamp(8, 48);
    let battery = charge.battery;
    let color = _color(&charge);
    let style = Style::new().fg(color);
    let cells = _cells(&charge, Meter { width, color });
    let edge = "─".repeat(usize::from(width));
    let percent = battery.percent.map_or_else(
        || "Unavailable".into(),
        |value| format!("{value:.0}%"),
    );
    let status = if charge.stale {
        "Readings stale"
    } else {
        battery.status.label()
    };
    let indicator =
        if battery.status == Status::Charging && !charge.stale {
            if charge.tick % 10 < 5 { "ϟ " } else { "  " }
        } else {
            ""
        };
    vec![
        Line::raw(""),
        Line::styled(format!("╭{edge}╮ "), style),
        Line::from(
            [
                vec![Span::styled("│", style)],
                cells,
                vec![Span::styled("├╮", style)],
            ]
            .concat(),
        ),
        Line::styled(format!("╰{edge}╯╯"), style),
        Line::styled(
            format!("{percent}  ·  {indicator}{status}"),
            style.add_modifier(Modifier::BOLD),
        ),
    ]
}

fn _color(charge: &Charge<'_>) -> Color {
    let battery = charge.battery;
    if matches!(battery.status, Status::Charging | Status::Full) {
        return Color::Green;
    }
    match battery.percent {
        Some(value) if value < 20.0 => Color::Red,
        Some(value) if value < 40.0 => Color::Yellow,
        _ => charge.accent,
    }
}

fn _cells(charge: &Charge<'_>, meter: Meter) -> Vec<Span<'static>> {
    let Meter { width, color } = meter;
    let percent = charge.battery.percent.unwrap_or(0.0);
    let charging =
        charge.battery.status == Status::Charging && !charge.stale;
    let moving = charge.tick.checked_rem(width).unwrap_or(0);
    (0..width)
        .map(|column| {
            let filled = f64::from(column.saturating_add(1))
                / f64::from(width)
                * 100.0
                <= percent;
            let bright = charging && column == moving;
            let symbol = if bright {
                "▓"
            } else if filled {
                "█"
            } else {
                "░"
            };
            Span::styled(
                symbol,
                Style::default().fg(if bright {
                    Color::White
                } else if filled {
                    color
                } else {
                    Color::DarkGray
                }),
            )
        })
        .collect()
}
