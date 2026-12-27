use super::{
    form::{Focus, Form, Intent},
    wheel::{Turn, Wheel},
};
use crate::clock;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Paragraph, Wrap},
};
use tui::{Panel, Region, Theme};

#[derive(Clone, Copy)]
pub(super) struct Editor<'a> {
    pub area: Rect,
    pub form: &'a Form,
    pub now: i64,
    pub theme: Theme,
}

struct Column<'a> {
    form: &'a Form,
    wheel: Wheel,
}

const QUESTION: &str = "What should I remind you about?";

pub(super) fn draw(frame: &mut Frame<'_>, editor: Editor<'_>) {
    let Editor {
        area,
        form,
        now,
        theme,
    } = editor;
    let [_, card, _] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(54),
        Constraint::Fill(1),
    ])
    .areas(area);
    let [_, card, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(13),
        Constraint::Fill(1),
    ])
    .areas(card);
    let panel = theme.panel(Panel {
        title: match &form.intent {
            Intent::Add => " New reminder ",
            Intent::Edit(_) => " Edit reminder ",
            Intent::Snooze(_) => " Snooze reminder ",
        },
        focused: true,
    });
    let inside = panel.inner(card);
    frame.render_widget(panel, card);

    let [content, due] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(1)])
            .areas(inside);
    match form.focus {
        Focus::Wheels => _wheels(
            frame,
            &Region {
                state: form,
                area: content,
                theme,
            },
        ),
        Focus::Message => {
            frame.render_widget(_message(form, theme), content);
        }
    }

    let label = _deadline(form, now);
    frame.render_widget(Paragraph::new(label).centered(), due);
}

fn _message(form: &Form, theme: Theme) -> Paragraph<'_> {
    Paragraph::new(vec![
        Line::styled(QUESTION, theme.heading()),
        Line::default(),
        Line::raw(format!("{}▏", form.message)),
    ])
    .centered()
    .wrap(Wrap { trim: false })
}

// today's deadlines show only the time, later ones the full stamp
fn _deadline(form: &Form, now: i64) -> String {
    let deadline = form.due(now);
    let time =
        if clock::local_date(deadline) == clock::local_date(now) {
            clock::time_of_day(deadline)
        } else {
            clock::stamp(deadline)
        };
    time.map_or_else(
        |_| "Time unavailable".to_owned(),
        |time| format!("At {time}"),
    )
}

fn _wheels(frame: &mut Frame<'_>, region: &Region<&Form>) {
    let &Region {
        area,
        state: form,
        theme,
    } = region;
    let [_, wheels, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(6),
        Constraint::Fill(1),
    ])
    .areas(area);
    let columns =
        Layout::horizontal([Constraint::Fill(1); 3]).split(wheels);
    for (wheel, area) in
        Wheel::ALL.into_iter().zip(columns.iter().copied())
    {
        _column(
            frame,
            Region {
                area,
                state: Column { form, wheel },
                theme,
            },
        );
    }
}

fn _column(frame: &mut Frame<'_>, region: Region<Column<'_>>) {
    let Region { area, state, theme } = region;
    let Column { form, wheel } = state;
    let focused = form.wheel == wheel;
    let mut lines = vec![Line::styled(
        wheel.label(),
        if focused {
            theme.heading()
        } else {
            theme.message(false)
        },
    )];
    for offset in [-2, -1, 0, 1, 2] {
        let number = wheel.at_offset(Turn {
            delay: form.delay,
            offset,
        });
        let style = match offset {
            0 if focused => {
                theme.heading().add_modifier(Modifier::REVERSED)
            }
            0 => Style::new().add_modifier(Modifier::BOLD),
            -1 | 1 => theme.message(false),
            _ => Style::new().fg(Color::DarkGray),
        };
        lines.push(Line::styled(format!("  {number:02}  "), style));
    }
    frame.render_widget(Paragraph::new(lines).centered(), area);
}
