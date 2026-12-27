use super::state::{Input, Popup, State};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    widgets::{Clear, Paragraph, Wrap},
};
use tui::{Panel, Scene};

struct Content {
    _title: &'static str,
    _controls: String,
    _text: String,
}

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&State>) {
    let Scene { state, theme } = scene;
    let Some(popup) = &state.popup else {
        return;
    };
    let Content {
        _title: title,
        _controls: controls,
        _text: text,
    } = _content(popup);
    let [_, center, _] = Layout::horizontal([
        Constraint::Percentage(5),
        Constraint::Percentage(90),
        Constraint::Percentage(5),
    ])
    .areas(frame.area());
    let [_, area, _] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(5),
        Constraint::Length(1),
    ])
    .areas(center);
    let block = theme.panel(Panel {
        title,
        focused: true,
    });
    let inner = block.inner(area);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);
    let [header, body] =
        Layout::vertical([Constraint::Length(5), Constraint::Min(1)])
            .areas(inner);
    frame.render_widget(
        Paragraph::new(controls).wrap(Wrap { trim: false }),
        header,
    );
    frame.render_widget(
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .scroll((state.scroll, 0)),
        body,
    );
}

fn _content(popup: &Popup) -> Content {
    match popup {
        Popup::Text(text) => Content {
            _title: " Details / help ",
            _controls: "Enter or Esc closes · PgUp/PgDn scroll"
                .into(),
            _text: text.clone(),
        },
        Popup::Review { plan, overwrite } => Content {
            _title: " Transfer review ",
            _controls: format!(
                "Existing files: {}\n\
                 o overwrite · s skip · Enter start · Esc cancel\n\
                 PgUp/PgDn scroll",
                if *overwrite { "OVERWRITE" } else { "SKIP" }
            ),
            _text: plan.summary(),
        },
        Popup::Delete { plan, value } => Content {
            _title: " Confirm deletion ",
            _controls: format!(
                "Type {}\n> {}\n\
                 Enter deletes · Esc cancels · PgUp/PgDn scroll",
                plan.confirmation,
                tui::escape_control(value)
            ),
            _text: plan.summary(),
        },
        Popup::Input { kind, value } => Content {
            _title: match kind {
                Input::Filter => " Filter ",
                Input::Location => " Location ",
                Input::Folder => " New remote folder ",
                Input::Bucket => " New private bucket ",
            },
            _controls: format!(
                "> {}\nEnter apply · Esc cancel",
                tui::escape_control(value)
            ),
            _text: String::new(),
        },
    }
}
