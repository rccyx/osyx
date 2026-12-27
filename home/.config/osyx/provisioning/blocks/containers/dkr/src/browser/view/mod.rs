use super::{Browser, Modal};
use crate::engine::{Health, Kind};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    text::{Line, Span},
    widgets::{List, Paragraph},
};
use tui::{Highlight, Panel, Theme};

mod modal;

pub struct ConsoleView<'a> {
    pub browser: &'a mut Browser,
    pub theme: Theme,
    pub endpoint: &'a str,
}

struct RowsView<'a> {
    area: Rect,
    browser: &'a mut Browser,
    theme: Theme,
}

const MODAL_MARGIN: Margin = Margin {
    horizontal: 3,
    vertical: 2,
};

const CONTAINER_KEYS: &str = concat!(
    "Enter shell  l logs  t processes  s start  x stop  ",
    "R restart  c copy"
);

const BROWSE_KEYS: &str = concat!(
    "Tab view  / filter  Space mark  C clean  W wipe  ",
    "U Compose  ? help  q quit"
);

pub(super) fn draw(frame: &mut Frame<'_>, view: ConsoleView<'_>) {
    let ConsoleView {
        browser,
        theme,
        endpoint,
    } = view;
    let [heading, tabs, list, status, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(4),
        Constraint::Length(2),
        Constraint::Length(2),
    ])
    .areas(frame.area());
    let title = Line::from(vec![
        Span::styled(" DKR  ", theme.heading()),
        Span::raw(_display(endpoint)),
    ]);
    frame.render_widget(title, heading);
    frame.render_widget(_tabs(browser.kind, theme), tabs);
    let rows = RowsView {
        area: list,
        browser: &mut *browser,
        theme,
    };
    _rows(frame, rows);
    frame.render_widget(_status(browser, theme), status);
    frame.render_widget(_keys(browser.kind), footer);
    let area = frame.area().inner(MODAL_MARGIN);
    browser.page = usize::from(area.height.saturating_sub(2));
    if let Some(modal) = &browser.modal {
        modal::draw(frame, modal::ModalView { area, modal, theme });
    }
}

fn _tabs(current: Kind, theme: Theme) -> Line<'static> {
    let titles = Kind::ALL.into_iter().flat_map(|kind| {
        let style = if kind == current {
            theme.heading()
        } else {
            theme.message(false)
        };
        [Span::styled(kind.title(), style), Span::raw("   ")]
    });
    Line::from(titles.collect::<Vec<_>>())
}

fn _rows(frame: &mut Frame<'_>, view: RowsView<'_>) {
    let RowsView {
        area,
        browser,
        theme,
    } = view;
    let query = _display(&browser.query);
    let title = if matches!(browser.modal, Some(Modal::Query)) {
        format!(" Filter › {query} ")
    } else if query.is_empty() {
        format!(" {} ", browser.kind.title())
    } else {
        format!(" {} · {query} ", browser.kind.title())
    };
    let rows = browser.rows.iter().map(|row| {
        let mark = if browser.marks.contains(&row.key()) {
            "● "
        } else {
            "  "
        };
        let used = if row.kind == Kind::Container {
            String::new()
        } else if row.used_by.is_empty() {
            "  ·  unused".into()
        } else {
            format!("  ·  {}", _display(&row.used_by.join(", ")))
        };
        let details = format!("  {}{used}", _display(&row.details));
        Line::from(vec![
            Span::styled(mark, theme.heading()),
            Span::raw(_display(&row.name)),
            Span::styled(details, theme.message(false)),
        ])
    });
    let panel = Panel {
        title: &title,
        focused: true,
    };
    let list = List::new(rows).block(theme.panel(panel));
    let highlight = Highlight {
        list,
        focused: true,
    };
    frame.render_stateful_widget(
        theme.select(highlight),
        area,
        &mut browser.cursor,
    );
}

fn _status(browser: &Browser, theme: Theme) -> Paragraph<'static> {
    let trouble = _trouble(browser);
    let text = browser.work.as_ref().map_or_else(
        || _idle(browser, &trouble),
        |work| format!("{}…", work.title),
    );
    Paragraph::new(_display(&text))
        .style(theme.message(!trouble.is_empty()))
}

fn _idle(browser: &Browser, trouble: &str) -> String {
    if browser.inventory.is_none() && trouble.is_empty() {
        return "Loading Docker inventory…".into();
    }
    [browser.notice.as_str(), trouble]
        .into_iter()
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

fn _trouble(browser: &Browser) -> String {
    match &browser.health {
        Health::Fresh => browser
            .inventory
            .iter()
            .flat_map(|inventory| inventory.warnings.iter())
            .map(|warning| tui::error_chain(warning))
            .collect::<Vec<_>>()
            .join(" · "),
        Health::Refresh(error) => format!(
            "Inventory refresh failed: {}",
            tui::error_chain(error.as_ref())
        ),
        Health::Events(error) => format!(
            "Docker events interrupted: {}",
            tui::error_chain(error.as_ref())
        ),
        Health::Disconnected => "Docker events disconnected".into(),
        Health::Stopped => "Inventory watch stopped".into(),
    }
}

fn _keys(kind: Kind) -> Paragraph<'static> {
    let keys = match kind {
        Kind::Container => CONTAINER_KEYS,
        Kind::Image => "Enter shell  s sort by size  Delete remove",
        Kind::Volume => "Enter inspect  Delete remove",
        Kind::Network => "Enter inspect",
    };
    Paragraph::new(format!("{keys}\n{BROWSE_KEYS}"))
}

// docker data is untrusted, so control characters never reach the tty
fn _display(text: &str) -> String {
    text.chars()
        .map(|ch| match ch {
            '\t' => ' ',
            ch if ch.is_control() => '�',
            ch => ch,
        })
        .collect()
}
