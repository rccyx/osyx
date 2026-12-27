use super::{_clean, Mode, State};
use crate::browser::{Error, preview::PreviewImage};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Paragraph, Wrap},
};
use tui::{FrameArea, Panel, Region, Theme};

pub(super) struct SampleView<'a> {
    pub state: &'a mut State,
    pub area: Rect,
    pub theme: Theme,
    pub renderer: &'a str,
}

pub(super) fn draw(frame: &mut Frame<'_>, view: SampleView<'_>) {
    let SampleView {
        state,
        area,
        theme,
        renderer,
    } = view;
    let title = state.selected().map_or_else(
        || " Specimen ".to_owned(),
        |face| format!(" {} ", face.label()),
    );
    let block = theme.panel(Panel {
        title: &title,
        focused: matches!(state.mode, Mode::Sample),
    });
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let Some(face) = state.selected() else {
        let empty = if state.query.is_empty() {
            "No fonts loaded"
        } else {
            "No matching faces"
        };
        frame.render_widget(Line::raw(empty), inner);
        return;
    };
    let path = _clean(&face.file.to_string_lossy());
    let [description, image] =
        Layout::vertical([Constraint::Length(3), Constraint::Min(0)])
            .areas(inner);
    let sample = if matches!(state.mode, Mode::Sample) {
        format!("Sample › {}", state.sample)
    } else {
        format!(
            "{} / {} / {} pt · {renderer}",
            state.points,
            state.points.saturating_add(5),
            state.points.saturating_add(17)
        )
    };
    frame.render_widget(
        Paragraph::new(format!(
            "{path}\nFace {}\n{sample}",
            face.index
        )),
        description,
    );
    _image(
        frame,
        Region {
            state: &mut state.preview.image,
            area: image,
            theme,
        },
    );
}

fn _image(
    frame: &mut Frame<'_>,
    region: Region<&mut Option<Result<PreviewImage, Error>>>,
) {
    let Region { state, area, theme } = region;
    match state {
        Some(Ok(specimen)) => {
            let area = specimen.note.map_or(area, |note| {
                let [label, body] = Layout::vertical([
                    Constraint::Length(1),
                    Constraint::Min(0),
                ])
                .areas(area);
                frame.render_widget(Line::raw(note), label);
                body
            });
            specimen.protocol.draw(FrameArea { frame, area });
        }
        Some(Err(error)) => frame.render_widget(
            Paragraph::new(_clean(&tui::error_chain(error)))
                .wrap(Wrap { trim: false })
                .style(theme.message(true)),
            area,
        ),
        None => frame.render_widget(Line::raw("Rendering…"), area),
    }
}
