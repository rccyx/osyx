use super::{
    popup,
    state::{State, Tab},
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};
use tui::{Panel, Region, Scene, Theme, escape_control};

mod journal;
mod units;

#[derive(Clone, Copy)]
struct Heading<'a> {
    state: &'a State,
    theme: Theme,
    header: Rect,
    tabs: Rect,
}

#[derive(Clone, Copy)]
pub struct Panes {
    pub subtitle: Rect,
    pub body: Rect,
    pub footer: Rect,
}

pub struct Body<'a> {
    pub state: &'a mut State,
    pub theme: Theme,
    pub panes: Panes,
}

const SMALL: &str = "Enlarge terminal to at least 70 × 18. q quits.";

pub fn draw(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    let area = frame.area();
    if area.width < 70 || area.height < 18 {
        frame.render_widget(Paragraph::new(SMALL), area);
        return;
    }
    let [header, tabs, subtitle, body, activity, footer] =
        Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Min(8),
            Constraint::Length(3),
            Constraint::Length(2),
        ])
        .areas(area);
    _header(
        frame,
        Heading {
            state,
            theme,
            header,
            tabs,
        },
    );
    let panes = Panes {
        subtitle,
        body,
        footer,
    };
    if state.in_journal() {
        journal::screen(
            frame,
            Body {
                state,
                theme,
                panes,
            },
        );
    } else {
        units::screen(
            frame,
            Body {
                state,
                theme,
                panes,
            },
        );
    }
    _activity(
        frame,
        &Region {
            state: &*state,
            theme,
            area: activity,
        },
    );
    if state.popup.is_some() {
        popup::draw(frame, Scene { state, theme });
    }
}

fn _activity(frame: &mut Frame<'_>, region: &Region<&State>) {
    let &Region { state, theme, area } = region;
    frame.render_widget(
        Paragraph::new(escape_control(&state.message))
            .wrap(Wrap { trim: false })
            .block(theme.panel(Panel {
                title: " Activity ",
                focused: false,
            })),
        area,
    );
}

fn _header(frame: &mut Frame<'_>, heading: Heading<'_>) {
    let Heading {
        state,
        theme,
        header,
        tabs,
    } = heading;
    let (dot, color) = if state.connected {
        ("●", theme.success)
    } else {
        ("○", theme.muted)
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" SVC  ", theme.heading()),
            Span::styled(
                format!("{dot} {}", state.scope.label()),
                Style::new().fg(color),
            ),
        ])),
        header,
    );
    let names = [
        (Tab::System, " System "),
        (Tab::User, " User "),
        (Tab::Journal, " Journal "),
    ];
    let spans = names
        .into_iter()
        .map(|(tab, name)| {
            let style = if state.tab == tab {
                theme.heading()
            } else {
                theme.muted_style()
            };
            Span::styled(name, style)
        })
        .collect::<Vec<_>>();
    frame.render_widget(Paragraph::new(Line::from(spans)), tabs);
}
