use super::{
    charge::{self, Charge},
    readout,
    state::State,
};
use crate::power::Battery;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Clear, Paragraph, Table, Wrap},
};
use tui::{Panel, Region, Scene, Theme};

const IDLE: &str = "Read-only · readings refresh every second";

const KEYS: &str =
    "Tab / ←→ select battery   r refresh   ? help   q quit";

const HELP: &str = "Tab / arrows   Select battery\n\
    r              Refresh now\n\
    ?              Toggle help\n\
    Esc            Close help / quit\n\
    q / Ctrl+C     Quit\n\
    \n\
    Green: charging or full. Amber/red: low charge.\n\
    Health compares full capacity with design capacity.\n\
    Time estimates use the current reported rate.\n\
    Unavailable readings depend on hardware support.";

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&State>) {
    let Scene { state, theme } = scene;
    let area = frame.area();
    if area.width < 68 || area.height < 24 {
        frame.render_widget(
            Paragraph::new("Enlarge terminal to 68 × 24. q: quit"),
            area,
        );
        return;
    }
    let [header, selection, charge_area, details, message, footer] =
        Layout::vertical([
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Length(8),
            Constraint::Min(8),
            Constraint::Length(2),
            Constraint::Length(2),
        ])
        .areas(area);
    frame.render_widget(_header(state, theme), header);
    frame.render_widget(_selection(state, theme), selection);
    let charge = Region {
        area: charge_area,
        state,
        theme,
    };
    match state.battery() {
        Some(battery) => {
            _charge(frame, &charge);
            _details(
                frame,
                &Region {
                    area: details,
                    state: battery,
                    theme,
                },
            );
        }
        None => _empty(frame, &charge),
    }
    frame.render_widget(_message(state), message);
    frame.render_widget(Paragraph::new(KEYS), footer);
    if state.help {
        _help(frame, theme);
    }
}

fn _charge(frame: &mut Frame<'_>, region: &Region<&State>) {
    let &Region { area, state, theme } = region;
    let Some(battery) = state.battery() else {
        return;
    };
    let lines = charge::lines(Charge {
        battery,
        tick: state.tick,
        width: area.width,
        stale: state.error.is_some(),
        accent: theme.accent(),
    });
    frame.render_widget(
        Paragraph::new(lines).alignment(Alignment::Center).block(
            theme.panel(Panel {
                title: " Charge ",
                focused: true,
            }),
        ),
        area,
    );
}

fn _details(frame: &mut Frame<'_>, region: &Region<&Battery>) {
    let &Region {
        area,
        state: battery,
        theme,
    } = region;
    let widths = [
        Constraint::Length(16),
        Constraint::Fill(1),
        Constraint::Length(14),
        Constraint::Fill(1),
    ];
    frame.render_widget(
        Table::new(readout::rows(battery), widths)
            .column_spacing(1)
            .block(theme.panel(Panel {
                title: " Battery condition ",
                focused: false,
            })),
        area,
    );
}

fn _empty(frame: &mut Frame<'_>, region: &Region<&State>) {
    let &Region { area, theme, .. } = region;
    frame.render_widget(
        Paragraph::new("No batteries detected")
            .alignment(Alignment::Center)
            .block(theme.panel(Panel {
                title: " Charge ",
                focused: true,
            })),
        area,
    );
}

fn _message(state: &State) -> Paragraph<'_> {
    let color = if state.error.is_some() {
        Color::Red
    } else {
        Color::DarkGray
    };
    Paragraph::new(state.error.as_deref().unwrap_or(IDLE))
        .style(Style::default().fg(color))
        .wrap(Wrap { trim: false })
}

fn _help(frame: &mut Frame<'_>, theme: Theme) {
    let area = frame
        .area()
        .centered(Constraint::Length(64), Constraint::Length(14));
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(HELP).wrap(Wrap { trim: false }).block(
            theme.panel(Panel {
                title: " Battery · help ",
                focused: true,
            }),
        ),
        area,
    );
}

fn _header(state: &State, theme: Theme) -> Paragraph<'static> {
    let source = match state.snapshot.external {
        Some(true) => "External power connected",
        Some(false) => "External power disconnected",
        None => "External power unavailable",
    };
    let color = if state.snapshot.external == Some(true) {
        Color::Green
    } else {
        Color::Gray
    };
    Paragraph::new(Line::from(vec![
        Span::styled(" BATTERY  ", theme.heading()),
        Span::styled(source, Style::default().fg(color)),
    ]))
}

fn _selection(state: &State, theme: Theme) -> Paragraph<'static> {
    let labels: Vec<Span<'static>> = state
        .snapshot
        .batteries
        .iter()
        .enumerate()
        .map(|(index, battery)| {
            let (marker, color) = if index == state.selected {
                ("●", theme.accent())
            } else {
                ("·", Color::DarkGray)
            };
            Span::styled(
                format!(" {marker} {} ", battery.id),
                Style::default().fg(color),
            )
        })
        .collect();
    Paragraph::new(Line::from(labels))
}
