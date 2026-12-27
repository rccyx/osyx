use self::tmux::Pane;
use crate::FrameArea;
use image::DynamicImage;
use ratatui::{
    crossterm::{style::force_color_output, terminal::window_size},
    layout::Size,
};
use ratatui_image::{
    FontSize, StatefulImage,
    protocol::{
        StatefulProtocol, StatefulProtocolType,
        halfblocks::Halfblocks, kitty::StatefulKitty,
    },
};
use std::{cell::Cell, env, io, process, rc::Rc};

mod probe;
mod tmux;

#[derive(Clone)]
pub struct Graphics {
    _cell: FontSize,
    _native: Option<Rc<Native>>,
}

pub struct Raster {
    _protocol: StatefulProtocol,
    _image: Option<(Rc<Native>, u32)>,
    _drawn: bool,
}

struct Native {
    _pane: Option<Pane>,
    _next: Cell<u32>,
}

fn _direct_candidate() -> Option<(FontSize, Option<Pane>)> {
    let size = window_size().ok()?;
    let cell = (
        size.width.checked_div(size.columns)?,
        size.height.checked_div(size.rows)?,
    );
    let supported =
        cell.0 != 0 && cell.1 != 0 && probe::supported(false);
    supported.then_some((FontSize::new(cell.0, cell.1), None))
}

fn _tmux_candidate() -> Option<(FontSize, Option<Pane>)> {
    let attachment = Pane::open().ok()?;
    (probe::supported(true) || attachment.terminal == "xterm-kitty")
        .then_some((attachment.cell, Some(attachment.pane)))
}

impl Graphics {
    #[must_use]
    pub fn detect() -> Self {
        force_color_output(true);
        let candidate = if env::var_os("TMUX").is_some() {
            _tmux_candidate()
        } else {
            _direct_candidate()
        };
        match candidate {
            Some((cell, pane)) => Self {
                _cell: cell,
                _native: Some(Rc::new(Native {
                    _pane: pane,
                    _next: Cell::new(
                        process::id().wrapping_mul(65_537).max(1),
                    ),
                })),
            },
            None => Self {
                _cell: FontSize::new(10, 20),
                _native: None,
            },
        }
    }

    #[must_use]
    pub const fn label(&self) -> &'static str {
        if self._native.is_some() {
            "Kitty graphics"
        } else {
            "Half-block preview"
        }
    }

    #[must_use]
    pub const fn native(&self) -> bool {
        self._native.is_some()
    }

    #[must_use]
    pub const fn pixels(&self, size: Size) -> Size {
        Size::new(
            size.width.saturating_mul(self._cell.width),
            size.height.saturating_mul(self._cell.height),
        )
    }

    #[must_use]
    pub fn image(&self, pixels: DynamicImage) -> Raster {
        let image = self
            ._native
            .as_ref()
            .map(|native| (Rc::clone(native), native._allocate()));
        let protocol =
            image.as_ref().map_or_else(
                || {
                    StatefulProtocolType::Halfblocks(
                        Halfblocks::default(),
                    )
                },
                |(native, id)| {
                    StatefulProtocolType::Kitty(StatefulKitty::new(
                        *id,
                        native._pane.is_some(),
                        true,
                    ))
                },
            );
        Raster {
            _protocol: StatefulProtocol::new(
                pixels, self._cell, None, protocol,
            ),
            _image: image,
            _drawn: false,
        }
    }
}

impl Raster {
    pub fn draw(&mut self, frame_area: FrameArea<'_, '_>) {
        let FrameArea { frame, area } = frame_area;
        if area.is_empty() {
            return;
        }
        frame.render_stateful_widget(
            StatefulImage::new(),
            area,
            &mut self._protocol,
        );
        self._drawn = true;
    }
}

impl Drop for Raster {
    fn drop(&mut self) {
        if self._drawn
            && let Some((native, id)) = &self._image
        {
            // drop has no caller, a stale image is cleared on next draw
            let _deleted = probe::write(
                io::stdout().lock(),
                probe::Escape {
                    tmux: native._pane.is_some(),
                    sequence: &format!(
                        "\x1b_Ga=d,d=I,i={id},q=2\x1b\\"
                    ),
                },
            );
        }
    }
}

impl Native {
    fn _allocate(&self) -> u32 {
        let id = self._next.get();
        self._next.set(id.wrapping_add(1).max(1));
        id
    }
}
