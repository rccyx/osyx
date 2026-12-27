use super::{Agenda, editor, form::Focus};
use crate::{clock, queue::Reminder};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    text::{Line, Span},
    widgets::{List, ListItem, Paragraph, Wrap},
};
use time::Date;
use tui::{Highlight, Panel, Region, Scene, Theme};

#[derive(Clone, Copy, Eq, PartialEq)]
enum Section {
    Due,
    Today,
    Tomorrow,
    Later,
    Completed,
}

#[derive(Clone, Copy)]
struct Today {
    now: i64,
    date: Option<Date>,
    history: bool,
}

#[derive(Clone, Copy)]
struct Rows<'a> {
    reminders: &'a [Reminder],
    selected: usize,
    today: Today,
    theme: Theme,
}

struct Listing<'a> {
    entries: Vec<ListItem<'a>>,
    selected: Option<usize>,
    due: usize,
}

#[derive(Clone, Copy)]
struct Look {
    now: i64,
    theme: Theme,
}

const MESSAGE_KEYS: &str = "Enter Save   Esc Back";
const SNOOZE_KEYS: &str =
    "← → Select   ↑ ↓ Spin   0-9 Type   Enter Snooze   Esc Cancel";
const WHEEL_KEYS: &str =
    "← → Select   ↑ ↓ Spin   0-9 Type   Enter Continue   Esc Cancel";
const HISTORY_KEYS: &str =
    "↑↓ Select   Enter Details   Tab Agenda   q Quit";
const EMPTY_KEYS: &str = "n Add reminder   Tab History   q Quit";
const AGENDA_KEYS: &str = "n New   Enter Details   e Edit   s Snooze   \
    d Done   Tab History   q Quit";

pub(super) fn draw(
    frame: &mut Frame<'_>,
    scene: Scene<&mut Agenda<'_>>,
) {
    let Scene {
        state: agenda,
        theme,
    } = scene;
    let area = frame.area();
    let [body, footer] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(2)])
            .areas(area);
    if let Some(form) = &agenda._form {
        editor::draw(
            frame,
            editor::Editor {
                area: body,
                form,
                now: agenda._now,
                theme,
            },
        );
    } else {
        _agenda(
            frame,
            Region {
                state: agenda,
                area: body,
                theme,
            },
        );
    }
    let status = agenda._status.as_ref().map_or_else(
        Line::default,
        |status| {
            Line::styled(
                status.text.as_str(),
                theme.message(status.error),
            )
        },
    );
    frame.render_widget(
        Paragraph::new(vec![Line::raw(_keys(agenda)), status]),
        footer,
    );
}

const fn _keys(agenda: &Agenda<'_>) -> &'static str {
    let Some(form) = &agenda._form else {
        return if agenda._history {
            HISTORY_KEYS
        } else if agenda._rows.is_empty() {
            EMPTY_KEYS
        } else {
            AGENDA_KEYS
        };
    };
    match form.focus {
        Focus::Message => MESSAGE_KEYS,
        Focus::Wheels if form.is_snooze() => SNOOZE_KEYS,
        Focus::Wheels => WHEEL_KEYS,
    }
}

fn _agenda(frame: &mut Frame<'_>, region: Region<&mut Agenda<'_>>) {
    let Region {
        state: agenda,
        area,
        theme,
    } = region;
    let details = if agenda._details {
        agenda._current().cloned()
    } else {
        None
    };
    let [list_area, details_area] = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(if details.is_some() { 6 } else { 0 }),
    ])
    .areas(area);
    let Listing {
        entries,
        selected,
        due,
    } = _listing(Rows {
        reminders: &agenda._rows,
        selected: agenda._selected,
        today: Today {
            now: agenda._now,
            date: clock::local_date(agenda._now),
            history: agenda._history,
        },
        theme,
    });
    let title = if agenda._history {
        " reminders · History ".to_owned()
    } else {
        format!(
            " reminders · {due} due · {} upcoming ",
            agenda._rows.len().saturating_sub(due)
        )
    };
    let list = List::new(entries).block(theme.panel(Panel {
        title: &title,
        focused: true,
    }));
    agenda._cursor.select(selected);
    frame.render_stateful_widget(
        theme.select(Highlight {
            list,
            focused: true,
        }),
        list_area,
        &mut agenda._cursor,
    );

    if let Some(row) = details {
        frame.render_widget(_details(&row, theme), details_area);
    }
}

// rows are grouped under section headings, so the selected row's
// list index shifts past every heading above it
fn _listing(rows: Rows<'_>) -> Listing<'_> {
    let Rows {
        reminders,
        selected: chosen,
        today,
        theme,
    } = rows;
    let look = Look {
        now: today.now,
        theme,
    };
    let mut entries = Vec::new();
    let mut selected = None;
    let mut previous = None;
    let mut due = 0usize;
    for (index, row) in reminders.iter().enumerate() {
        let section = _section(row, today);
        if section == Section::Due {
            due = due.saturating_add(1);
        }
        if previous != Some(section) {
            let heading =
                Line::styled(section.label(), theme.heading());
            entries.push(ListItem::new(heading));
            previous = Some(section);
        }
        if index == chosen {
            selected = Some(entries.len());
        }
        entries.push(_row(row, look));
    }
    if entries.is_empty() {
        let empty = if today.history {
            "No completed reminders"
        } else {
            "No reminders"
        };
        entries.push(ListItem::new(empty));
    }
    Listing {
        entries,
        selected,
        due,
    }
}

fn _details(row: &Reminder, theme: Theme) -> Paragraph<'_> {
    let mut lines = vec![
        Line::raw(row.message.as_str()),
        Line::raw(format!("Due {}", _stamp(row.due))),
    ];
    if let Some(done) = row.done {
        lines.push(Line::raw(format!("Completed {}", _stamp(done))));
    } else if let Some(sent) = row.sent {
        lines.push(Line::raw(format!(
            "Alert accepted {}",
            _stamp(sent)
        )));
    } else if row.retry_at != 0 {
        lines.push(Line::raw("Desktop alert pending retry"));
    }
    Paragraph::new(lines).wrap(Wrap { trim: false }).block(
        theme.panel(Panel {
            title: " Details ",
            focused: false,
        }),
    )
}

impl Section {
    const fn label(self) -> &'static str {
        match self {
            Self::Due => "DUE",
            Self::Today => "TODAY",
            Self::Tomorrow => "TOMORROW",
            Self::Later => "LATER",
            Self::Completed => "COMPLETED",
        }
    }
}

fn _section(row: &Reminder, today: Today) -> Section {
    if today.history {
        return Section::Completed;
    }
    if row.due <= today.now {
        return Section::Due;
    }
    let date = clock::local_date(row.due);
    if date == today.date {
        return Section::Today;
    }
    let tomorrow = today.date.and_then(Date::next_day);
    if date.is_some() && date == tomorrow {
        return Section::Tomorrow;
    }
    Section::Later
}

fn _row(row: &Reminder, look: Look) -> ListItem<'_> {
    let Look { now, theme } = look;
    let lead = if row.done.is_some()
        || clock::local_date(row.due) != clock::local_date(now)
    {
        _stamp(row.done.unwrap_or(row.due))
    } else {
        clock::time_of_day(row.due)
            .unwrap_or_else(|_| "time unavailable".to_owned())
    };
    let delta = row.due.saturating_sub(now);
    let remaining = clock::countdown(delta);
    let status = if row.done.is_some() {
        String::new()
    } else if delta > 0 {
        format!(" · in {remaining}")
    } else if delta >= -clock::SECOND {
        " · due now".to_owned()
    } else {
        format!(" · {remaining} overdue")
    };
    let retry = if row.retry_at == 0 {
        ""
    } else {
        " · alert pending retry"
    };
    ListItem::new(Line::from(vec![
        Span::styled(format!("{lead}  "), theme.message(false)),
        Span::raw(row.message.as_str()),
        Span::styled(
            format!("{status}{retry}"),
            theme.message(delta <= 0 && row.done.is_none()),
        ),
    ]))
}

fn _stamp(timestamp: i64) -> String {
    clock::stamp(timestamp)
        .unwrap_or_else(|_| "time unavailable".to_owned())
}
