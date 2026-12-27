use super::super::state::State;
use crate::transfer::{Choice, Entry, Operation};
use ratatui::{
    Frame,
    layout::Constraint,
    style::{Color, Style},
    text::Line,
    widgets::{Clear, List, ListItem, Paragraph, Wrap},
};
use tui::{Highlight, Panel, Scene, Theme};

const REMOVAL: &str = " Review removal · y/Y delete · n/Esc cancel ";

const REMOVE_HELP: &str =
    "Select an entry and press d or Delete to review removal.
Space marks entries for batch removal.
Press y or Y to permanently delete.";

const TRANSFER_HELP: &str = "Destination begins at home. \
    Tab switches panes.
Space in the destination pane selects or clears a target directory.
Without a selected target, the current destination directory is used.
a or F5 reviews the operation. Press y to apply.
For collisions, s skips and r merges directories or overwrites files.";

const BROWSE_HELP: &str = "Enter or Right opens a directory.
Backspace or Left moves to its parent.
Space toggles marks across directories.
/ searches recursively within the active pane.
Enter or Right leaves query entry.
Backspace or Left erases the last query character.";

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    if !state.help && state.review.is_none() {
        return;
    }

    let full = frame.area();
    let area = full.centered(
        Constraint::Length(full.width.saturating_sub(6).min(110)),
        Constraint::Length(full.height.saturating_sub(4).min(25)),
    );

    frame.render_widget(Clear, area);

    let operation = state.operation;
    let Some(review) = &mut state.review else {
        frame.render_widget(_help(operation, theme), area);
        return;
    };

    let rows: Vec<_> = review
        .plan
        .entries
        .iter()
        .map(|entry| _row(entry, review.plan.operation))
        .collect();

    let title = if operation == Operation::Remove {
        REMOVAL.to_owned()
    } else {
        format!(
            " Review {} · y apply · n/Esc cancel · s skip · \
             r merge/overwrite ",
            operation.label(),
        )
    };

    let list = theme.select(Highlight {
        list: List::new(rows).block(theme.panel(Panel {
            title: &title,
            focused: true,
        })),
        focused: true,
    });

    frame.render_stateful_widget(list, area, &mut review.selection);
}

fn _row(entry: &Entry, operation: Operation) -> ListItem<'static> {
    let choice = match entry.choice {
        Choice::Create if operation == Operation::Remove => {
            "permanently delete"
        }
        Choice::Create => "ready",
        Choice::Pending => "COLLISION · choose s/r",
        Choice::Skip => "skip",
        Choice::Replace => "merge directories / overwrite files",
    };

    let color = if entry.choice == Choice::Pending {
        Color::Yellow
    } else {
        Color::Gray
    };

    let target =
        entry.destination.as_ref().map_or_else(String::new, |path| {
            format!(" → {}", crate::path::label(path))
        });

    ListItem::new(vec![
        Line::raw(format!(
            "{}{target}",
            crate::path::label(&entry.source)
        )),
        Line::styled(choice, Style::default().fg(color)),
        Line::raw(""),
    ])
}

fn _help(operation: Operation, theme: Theme) -> Paragraph<'static> {
    let actions = if operation == Operation::Remove {
        REMOVE_HELP
    } else {
        TRANSFER_HELP
    };

    let help = format!(
        "{BROWSE_HELP}\n\n{actions}\n\nEsc closes this help."
    );

    Paragraph::new(help).wrap(Wrap { trim: false }).block(
        theme.panel(Panel {
            title: " Help ",
            focused: true,
        }),
    )
}
