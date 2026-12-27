use super::{
    super::{FieldIntent, Modal, Viewer},
    _display,
};
use ratatui::{
    Frame,
    layout::Rect,
    text::Line,
    widgets::{Clear, Paragraph},
};
use tui::{Panel, Theme};

#[derive(Clone, Copy)]
pub struct ModalView<'a> {
    pub area: Rect,
    pub modal: &'a Modal,
    pub theme: Theme,
}

#[derive(Clone, Copy)]
struct ViewerPanel<'a> {
    area: Rect,
    theme: Theme,
    viewer: &'a Viewer,
    footer: &'a str,
}

#[derive(Clone, Copy)]
struct Prompt<'a> {
    area: Rect,
    theme: Theme,
    title: &'a str,
    text: &'a str,
}

const WIPE_SCOPES: &str = "\
1  Containers
2  Images
3  Volumes
4  All three

Esc cancel";

const REVIEW_FOOTER: &str =
    " Enter confirm   Esc cancel   PgUp/PgDn scroll ";

const VIEW_FOOTER: &str = " Esc close   PgUp/PgDn scroll ";

pub(super) fn draw(frame: &mut Frame<'_>, view: ModalView<'_>) {
    let ModalView { area, modal, theme } = view;
    match modal {
        Modal::Query => (),
        Modal::Wipe => {
            let prompt = Prompt {
                area,
                theme,
                title: " Wipe scope ",
                text: WIPE_SCOPES,
            };
            _prompt(frame, prompt);
        }
        Modal::Input(field) => {
            let title = _field_title(&field.intent);
            let text = format!(
                "{}\n\nEnter continue   Esc cancel",
                _display(&field.text)
            );
            let prompt = Prompt {
                area,
                theme,
                title,
                text: &text,
            };
            _prompt(frame, prompt);
        }
        Modal::Review(review) => {
            let footer =
                _review_footer(review.confirmation.as_deref());
            let viewer = &review.viewer;
            let footer = footer.as_str();
            let panel = ViewerPanel {
                area,
                theme,
                viewer,
                footer,
            };
            _viewer(frame, panel);
        }
        Modal::View(viewer) => {
            let footer = VIEW_FOOTER;
            let panel = ViewerPanel {
                area,
                theme,
                viewer,
                footer,
            };
            _viewer(frame, panel);
        }
    }
}

const fn _field_title(intent: &FieldIntent) -> &'static str {
    match intent {
        FieldIntent::Source(_) => " Container source path ",
        FieldIntent::Destination { .. } => {
            " Local destination directory "
        }
    }
}

fn _review_footer(confirmation: Option<&str>) -> String {
    confirmation.map_or_else(
        || REVIEW_FOOTER.into(),
        |typed| {
            let typed = _display(typed);
            format!(
                " Type WIPE › {typed}   Enter apply   Esc cancel "
            )
        },
    )
}

fn _prompt(frame: &mut Frame<'_>, prompt: Prompt<'_>) {
    let Prompt {
        area,
        theme,
        title,
        text,
    } = prompt;
    let panel = Panel {
        title,
        focused: true,
    };
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(text).block(theme.panel(panel)),
        area,
    );
}

fn _viewer(frame: &mut Frame<'_>, panel: ViewerPanel<'_>) {
    let ViewerPanel {
        area,
        theme,
        viewer,
        footer,
    } = panel;
    let title = format!(" {} ", _display(&viewer.title));
    let page = usize::from(area.height.saturating_sub(2));
    let lines = viewer
        .lines
        .iter()
        .skip(viewer.first(page))
        .take(page)
        .map(|line| Line::from(_display(line)))
        .collect::<Vec<_>>();
    let block = theme
        .panel(Panel {
            title: &title,
            focused: true,
        })
        .title_bottom(footer);
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(lines)
            .scroll((0, viewer.horizontal))
            .block(block),
        area,
    );
}
