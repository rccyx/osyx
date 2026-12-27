use super::{
    pane::{Node, Pane},
    state::State,
};
use crate::transfer::{Operation, Progress};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Gauge, List, ListItem, Paragraph, Wrap},
};
use std::path::{Path, PathBuf};
use tui::{Highlight, Marks, Panel, Region, Scene, Theme};

mod popup;

struct PaneView<'a> {
    pane: &'a mut Pane,
    area: Rect,
    marked: Option<&'a Marks<PathBuf>>,
    target: Option<&'a Path>,
    focused: bool,
    title: &'static str,
    theme: Theme,
}

const SMALL: &str = "Enlarge terminal to 70 × 20. q: quit";
const MOVES: &str = "↑↓ select  →/Enter open  ←/Backspace parent";
const KEYS: &str = "Space mark  / search  r refresh  ? help  q quit";
const REMOVE_KEYS: &str = "Delete review removal";
const TRANSFER_KEYS: &str =
    "Tab pane  Space mark/select target  a/F5 review";

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    let area = frame.area();
    if area.width < 70 || area.height < 20 {
        frame.render_widget(Paragraph::new(SMALL), area);
        return;
    }
    let [header, body, progress, message, footer] =
        Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(8),
            Constraint::Length(3),
            Constraint::Length(2),
            Constraint::Length(3),
        ])
        .areas(area);
    frame.render_widget(_heading(state, theme), header);
    _panes(
        frame,
        Region {
            state: &mut *state,
            theme,
            area: body,
        },
    );
    if let Some(transfer) = &state.progress {
        frame.render_widget(_progress(transfer, theme), progress);
    }
    frame.render_widget(
        Paragraph::new(state.message.as_str())
            .style(theme.message(state.error))
            .wrap(Wrap { trim: false }),
        message,
    );
    let actions = if state.operation == Operation::Remove {
        REMOVE_KEYS
    } else {
        TRANSFER_KEYS
    };
    let lines =
        vec![Line::raw(MOVES), Line::raw(KEYS), Line::raw(actions)];
    frame.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }),
        footer,
    );
    popup::draw(frame, Scene { state, theme });
}

fn _heading(state: &State, theme: Theme) -> Paragraph<'static> {
    let mut heading = vec![Line::from(vec![
        Span::styled(
            format!(" {}  ", state.operation.label().to_uppercase()),
            theme.heading(),
        ),
        Span::raw(format!("{} marked", state.marked.entries().len())),
    ])];
    if let Some(destination) = state.destination() {
        heading.push(Line::raw(format!(
            " Target: {}",
            crate::path::label(destination)
        )));
    }
    Paragraph::new(heading)
}

// the source pane shows marks, the destination pane shows the target
fn _panes(frame: &mut Frame<'_>, region: Region<&mut State>) {
    let Region {
        state,
        theme,
        area: body,
    } = region;
    let areas = if state.panes.len() == 1 {
        vec![body]
    } else {
        Layout::horizontal([
            Constraint::Percentage(50),
            Constraint::Percentage(50),
        ])
        .split(body)
        .to_vec()
    };
    let panes = state.panes.iter_mut().zip(areas).enumerate();
    for (index, (pane, area)) in panes {
        let source = index == 0;
        let mut view = PaneView {
            pane,
            area,
            marked: source.then_some(&state.marked),
            target: state.target.as_deref().filter(|_| index == 1),
            focused: index == state.active,
            title: if source { "Source" } else { "Destination" },
            theme,
        };
        _pane(frame, &mut view);
    }
}

fn _progress(transfer: &Progress, theme: Theme) -> Gauge<'static> {
    let percent = transfer
        .finished
        .saturating_mul(100)
        .checked_div(transfer.total)
        .unwrap_or(0)
        .min(100);
    Gauge::default()
        .block(theme.panel(Panel {
            title: " Progress ",
            focused: false,
        }))
        .gauge_style(Style::default().fg(Color::Green))
        .percent(u16::try_from(percent).unwrap_or(0))
        .label(format!(
            "{} · {}/{} entries · {} / {} bytes",
            crate::path::label(&transfer.path),
            transfer.completed,
            transfer.count,
            transfer.finished,
            transfer.total
        ))
}

fn _pane(frame: &mut Frame<'_>, view: &mut PaneView<'_>) {
    let rows: Vec<_> =
        view.pane.rows.iter().map(|node| _row(view, node)).collect();
    let pane = &mut *view.pane;
    let title = format!(
        " {}: {} ",
        view.title,
        crate::path::label(&pane.root)
    );
    let query = if pane.searching {
        let cursor = if pane.editing { "▏" } else { "" };
        format!(" / {}{cursor} ", pane.query)
    } else {
        String::new()
    };
    let block = view
        .theme
        .panel(Panel {
            title: &title,
            focused: view.focused,
        })
        .title_bottom(query);
    frame.render_stateful_widget(
        view.theme.select(Highlight {
            list: List::new(rows).block(block),
            focused: view.focused,
        }),
        view.area,
        &mut pane.selection,
    );
}

// search results show their path under the pane root, a plain
// listing shows just the name
fn _row(view: &PaneView<'_>, node: &Node) -> ListItem<'static> {
    let name = if view.pane.searching {
        node.path
            .strip_prefix(&view.pane.root)
            .unwrap_or(&node.path)
    } else {
        Path::new(node.path.file_name().unwrap_or_default())
    };
    let marked = view
        .marked
        .is_some_and(|marks| marks.entries().contains(&node.path));
    let picked = marked || view.target == Some(node.path.as_path());
    ListItem::new(format!(
        "{} {}{}{}",
        if picked { "[✓]" } else { "[ ]" },
        crate::path::label(name),
        if node.directory { "/" } else { "" },
        if node.symlink { " @" } else { "" }
    ))
}
