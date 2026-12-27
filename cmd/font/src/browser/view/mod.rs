use super::{
    files::Files,
    state::{Mode, State},
};
use crate::settings::Target;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::{Line, Span},
    widgets::{List, Paragraph, Wrap},
};
use tui::{Highlight, Panel, Region, Theme};

mod sample;

pub struct BrowserView<'a> {
    pub state: &'a mut State,
    pub theme: Theme,
    pub renderer: &'a str,
    pub busy: bool,
}

struct FontView<'a> {
    state: &'a mut State,
    area: Rect,
    theme: Theme,
    renderer: &'a str,
}

#[derive(Clone, Copy)]
struct TextPanel<'a> {
    area: Rect,
    theme: Theme,
    title: &'a str,
    text: &'a str,
    scroll: u16,
}

struct TitledList<'a> {
    title: &'a str,
    list: List<'a>,
}

pub(super) fn draw(frame: &mut Frame<'_>, view: BrowserView<'_>) {
    let BrowserView {
        state,
        theme,
        renderer,
        busy,
    } = view;
    let [header, body, notice, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(2),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    frame.render_widget(
        Line::from(Span::styled(" FONT ", theme.heading())),
        header,
    );
    _body(
        frame,
        FontView {
            state,
            area: body,
            theme,
            renderer,
        },
    );
    let message = if busy { "Working…" } else { &state.notice };
    frame.render_widget(
        Paragraph::new(_clean(message))
            .wrap(Wrap { trim: false })
            .style(theme.message(!busy && state.error)),
        notice,
    );
    let keys = if busy {
        ""
    } else {
        _help(&state.mode, state.families.title().is_some())
    };
    frame.render_widget(Line::raw(keys), footer);
}

fn _body(frame: &mut Frame<'_>, view: FontView<'_>) {
    let FontView {
        state,
        area,
        theme,
        renderer,
    } = view;
    let scroll = state.scroll;
    match &mut state.mode {
        Mode::Files(files) => _files_view(
            frame,
            Region {
                state: files,
                area,
                theme,
            },
        ),
        Mode::Defaults(lines) => _text_panel(
            frame,
            TextPanel {
                area,
                theme,
                title: " Defaults ",
                text: &lines.join("\n"),
                scroll,
            },
        ),
        Mode::Review(plan) => _text_panel(
            frame,
            TextPanel {
                area,
                theme,
                title: " Review ",
                text: &plan.text(),
                scroll,
            },
        ),
        _ => _browse(
            frame,
            FontView {
                state,
                area,
                theme,
                renderer,
            },
        ),
    }
}

fn _browse(frame: &mut Frame<'_>, view: FontView<'_>) {
    let FontView {
        state,
        area,
        theme,
        renderer,
    } = view;
    let [left, right] = Layout::horizontal([
        Constraint::Percentage(36),
        Constraint::Percentage(64),
    ])
    .areas(area);
    let region = Region {
        state: &mut *state,
        area: left,
        theme,
    };
    if matches!(region.state.mode, Mode::Targets) {
        _targets(frame, region);
    } else {
        _families(frame, region);
    }
    sample::draw(
        frame,
        sample::SampleView {
            state,
            area: right,
            theme,
            renderer,
        },
    );
}

fn _targets(frame: &mut Frame<'_>, region: Region<&mut State>) {
    let Region { state, area, theme } = region;
    let points = state.points;
    let rows = Target::ALL.map(|target| _target_row(target, points));
    let list = TitledList {
        title: " Use in… ",
        list: List::new(rows),
    };
    frame.render_stateful_widget(
        _focused_list(theme, list),
        area,
        &mut state.targets,
    );
}

fn _families(frame: &mut Frame<'_>, region: Region<&mut State>) {
    let Region { state, area, theme } = region;
    let level =
        state.families.title().unwrap_or("Installed families");
    let title = if state.query.is_empty()
        && !matches!(state.mode, Mode::Filter)
    {
        format!(" {level} ")
    } else {
        format!(" {level} / {} ", state.query)
    };
    let list = TitledList {
        title: &title,
        list: List::new(state.families.labels()),
    };
    frame.render_stateful_widget(
        _focused_list(theme, list),
        area,
        &mut state.families.cursor,
    );
}

fn _target_row(target: Target, points: u16) -> String {
    if matches!(target, Target::Gtk) {
        format!("{} · {points} pt", target.label())
    } else {
        target.label().into()
    }
}

fn _files_view(frame: &mut Frame<'_>, region: Region<&mut Files>) {
    let Region {
        state: files,
        area,
        theme,
    } = region;
    let title = format!(
        " Import · {} · {} marked ",
        _clean(&files.root.to_string_lossy()),
        files.marked.entries().len()
    );
    let rows = files.entries.iter().map(|entry| {
        let name = entry.path.file_name().map_or_else(
            || entry.path.to_string_lossy(),
            std::ffi::OsStr::to_string_lossy,
        );
        let mark = if files.marked.entries().contains(&entry.path) {
            "*"
        } else {
            " "
        };
        let label =
            if files.root.parent() == Some(entry.path.as_path()) {
                "../".into()
            } else if entry.directory {
                format!("{}/", _clean(&name))
            } else {
                _clean(&name)
            };
        format!("{mark} {label}")
    });
    let list = TitledList {
        title: &title,
        list: List::new(rows),
    };
    frame.render_stateful_widget(
        _focused_list(theme, list),
        area,
        &mut files.cursor,
    );
}

fn _text_panel(frame: &mut Frame<'_>, panel: TextPanel<'_>) {
    let TextPanel {
        area,
        theme,
        title,
        text,
        scroll,
    } = panel;
    let lines = text
        .lines()
        .map(|line| Line::raw(_clean(line)))
        .collect::<Vec<_>>();
    frame.render_widget(
        Paragraph::new(lines)
            .block(theme.panel(Panel {
                title,
                focused: true,
            }))
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0)),
        area,
    );
}

fn _focused_list(theme: Theme, titled: TitledList<'_>) -> List<'_> {
    let TitledList { title, list } = titled;
    let list = list.block(theme.panel(Panel {
        title,
        focused: true,
    }));
    theme.select(Highlight {
        list,
        focused: true,
    })
}

const fn _help(mode: &Mode, open: bool) -> &'static str {
    match mode {
        Mode::Browse if open => {
            "↑↓ faces  / filter  s sample  r refresh  Enter use in…  \
             Esc families"
        }
        Mode::Browse => {
            "↑↓ families  / filter  Enter open  i import  r refresh  \
             d defaults  q quit"
        }
        Mode::Filter | Mode::Sample => {
            "Type or paste   Enter finish   Esc back"
        }
        Mode::Files(_) => {
            "↑↓ browse   Space mark   Enter open/review   r review marked   \
             Esc back"
        }
        Mode::Targets => {
            "↑↓ target   +/- GTK size   Enter review   Esc back"
        }
        Mode::Defaults(_) => "↑↓ scroll   Esc back",
        Mode::Review(_) => "↑↓ scroll   Enter apply   Esc cancel",
    }
}

// control bytes in file names would move the cursor or recolor the screen
fn _clean(text: &str) -> String {
    text.chars()
        .map(|ch| {
            if ch.is_control() && ch != '\n' {
                '�'
            } else {
                ch
            }
        })
        .collect()
}
