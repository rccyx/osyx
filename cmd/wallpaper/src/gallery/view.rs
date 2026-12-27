use super::{
    geometry::Geometry,
    images::{Content, Images, Key},
    state::State,
};
use crate::library;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};
use tui::Theme;

pub(super) struct Scene<'a> {
    pub state: &'a State,
    pub layout: &'a Geometry,
    pub images: &'a mut Images,
    pub theme: Theme,
    pub renderer: &'a str,
    pub busy: bool,
}

struct Preview<'a> {
    state: &'a State,
    area: Rect,
    images: &'a mut Images,
    theme: Theme,
}

struct Tile<'content> {
    content: Content<'content>,
    area: Rect,
    detail: bool,
    theme: Theme,
}

pub(super) fn draw(frame: &mut Frame<'_>, mut scene: Scene<'_>) {
    _header(frame, &scene);
    _tiles(frame, &mut scene);
    _preview(
        frame,
        Preview {
            state: scene.state,
            area: scene.layout.preview,
            images: scene.images,
            theme: scene.theme,
        },
    );
    _footer(frame, &scene);
}

fn _header(frame: &mut Frame<'_>, scene: &Scene<'_>) {
    let Scene {
        state,
        layout,
        theme,
        ..
    } = scene;
    let directory =
        tui::escape_control(&state.root.to_string_lossy());
    let heading = if state.search || !state.query.is_empty() {
        format!("{directory}  / {}", state.query)
    } else {
        directory
    };
    frame.render_widget(
        Line::from(vec![
            Span::styled(" WALLPAPER  ", theme.heading()),
            Span::raw(heading),
        ]),
        layout.header,
    );
}

fn _tiles(frame: &mut Frame<'_>, scene: &mut Scene<'_>) {
    let (state, layout, theme) =
        (scene.state, scene.layout, scene.theme);
    for index in 0..layout.capacity() {
        let row = state.top.saturating_add(index);
        let Some(path) = state.path(row) else { break };
        let tile = layout.tile(index);
        let selected = row == state.selected;
        let style = if selected {
            theme.heading()
        } else {
            theme.message(false)
        };
        let marker = if selected { "›" } else { " " };
        frame.render_widget(
            Line::styled(
                format!("{marker} {}", library::name(path)),
                style,
            ),
            Rect::new(tile.x, tile.bottom(), tile.width, 1),
        );
        _image(
            frame,
            Tile {
                content: scene.images.get(&Key::Tile(path.clone())),
                area: tile,
                detail: false,
                theme,
            },
        );
    }
}

fn _footer(frame: &mut Frame<'_>, scene: &Scene<'_>) {
    let Scene {
        state,
        layout,
        theme,
        renderer,
        busy,
        ..
    } = scene;
    let status = if *busy { "Working…" } else { &state.status };
    frame.render_widget(
        Paragraph::new(status)
            .wrap(Wrap { trim: false })
            .style(theme.message(state.error && !busy)),
        layout.status,
    );
    let help = if state.search {
        "Type to filter   Enter finish   Esc back"
    } else {
        "Arrows / mouse select   / search   r rescan   Enter apply   q quit"
    };
    frame.render_widget(
        Line::raw(format!("{help}  ·  {renderer}")),
        layout.footer,
    );
}

fn _preview(frame: &mut Frame<'_>, preview: Preview<'_>) {
    let Preview {
        state,
        area,
        images,
        theme,
    } = preview;
    let block = theme.panel(tui::Panel {
        title: " Preview ",
        focused: false,
    });
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let Some(path) = state.path(state.selected) else {
        return;
    };
    let [body, name] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(1)])
            .areas(inner);
    frame.render_widget(Line::raw(library::name(path)), name);
    _image(
        frame,
        Tile {
            content: images.get(&Key::Preview(path.clone())),
            area: body,
            detail: true,
            theme,
        },
    );
}

fn _image(frame: &mut Frame<'_>, tile: Tile<'_>) {
    let Tile {
        content,
        area,
        detail,
        theme,
    } = tile;
    match content {
        Content::Raster(raster) => {
            raster.draw(tui::FrameArea { frame, area });
        }
        Content::Failed(error) => frame.render_widget(
            Paragraph::new(if detail {
                tui::escape_control(&tui::error_chain(error))
            } else {
                "Preview failed".into()
            })
            .style(theme.message(true))
            .wrap(Wrap { trim: false }),
            area,
        ),
        Content::Loading => frame.render_widget(Line::raw("…"), area),
    }
}
