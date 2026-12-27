use super::{
    _center, Size,
    review::{ReviewView, review},
};
use crate::browser::{pane::Pane, popup::Destination};
use ratatui::{Frame, widgets::ListItem};
use tui::{Scene, escape_control};

pub(super) struct DestinationView<'a> {
    pub(super) destination: &'a mut Destination,
    pub(super) panes: &'a [Pane; 2],
    pub(super) error: Option<&'a str>,
}

pub(super) fn draw(
    frame: &mut Frame<'_>,
    scene: Scene<DestinationView<'_>>,
) {
    let Scene { state, theme } = scene;
    let rows = state
        .panes
        .iter()
        .enumerate()
        .map(|(index, pane)| {
            ListItem::new(format!(
                "{}{} · {}",
                if index == 0 { "Local" } else { "USB" },
                if pane.readonly { " [read-only]" } else { "" },
                escape_control(&pane.path().display().to_string()),
            ))
        })
        .collect();
    review(
        frame,
        Scene {
            state: ReviewView {
                area: _center(
                    frame.area(),
                    Size {
                        width: 90,
                        height: 10,
                    },
                ),
                title: if state.destination.moving {
                    " Move to "
                } else {
                    " Copy to "
                },
                caption: "Choose a destination folder".into(),
                rows,
                cursor: &mut state.destination.cursor,
                footer: "↑↓ choose   Enter review   Esc cancel",
                error: state.error,
            },
            theme,
        },
    );
}
