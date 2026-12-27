use super::{Gallery, Grid};
use crate::palette::{Palette, SWATCHES};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
};
use tui::{Panel, Region, Scene};

struct Card<'a> {
    palette: &'a Palette,
    active: bool,
    focused: bool,
}

impl Gallery<'_> {
    pub fn draw(&mut self, scene: Scene<&mut Frame<'_>>) {
        let Scene {
            state: frame,
            theme,
        } = scene;

        let area = frame.area();

        if area.height < 10 || area.width < 10 {
            self._grid = Grid::new(Rect::default(), 0);
            frame.render_widget(
                Paragraph::new("Resize to view flavors"),
                area,
            );
            return;
        }

        let header = Rect::new(area.x, area.y, area.width, 1);
        let search =
            Rect::new(area.x, header.bottom(), area.width, 1);
        let grid = Rect::new(
            area.x,
            search.bottom(),
            area.width,
            area.height.saturating_sub(7),
        );
        let preview = Rect::new(area.x, grid.bottom(), area.width, 4);
        let footer =
            Rect::new(area.x, preview.bottom(), area.width, 1);

        self._grid = Grid::new(grid, self._grid.first_row());
        self._grid.include(self._selected);

        frame.render_widget(
            Paragraph::new("Desktop flavors").style(theme.heading()),
            header,
        );

        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("Search  ", theme.muted_style()),
                Span::raw(tui::escape_control(&self._query)),
                Span::styled("▏", theme.heading()),
            ])),
            search,
        );

        self._cards(Region {
            area: grid,
            state: &mut *frame,
            theme,
        });

        self._preview(Region {
            area: preview,
            state: &mut *frame,
            theme,
        });

        self._footer(Region {
            area: footer,
            state: frame,
            theme,
        });
    }

    fn _cards(&self, region: Region<&mut Frame<'_>>) {
        let Region {
            area,
            state: frame,
            theme,
        } = region;

        if self._matches.is_empty() {
            frame.render_widget(
                Paragraph::new("No matching flavors")
                    .style(theme.muted_style()),
                area,
            );
            return;
        }

        let cards =
            self._grid.slots().map_while(|(position, area)| {
                let index = *self._matches.get(position)?;
                let palette = self._catalog.palettes.get(index)?;
                Some((position, index, area, palette))
            });

        for (position, index, area, palette) in cards {
            let card = Card {
                palette,
                active: self._catalog.active == Some(index),
                focused: self._selected == position,
            };

            _card(
                frame,
                Region {
                    area,
                    theme,
                    state: card,
                },
            );
        }
    }

    fn _preview(&self, region: Region<&mut Frame<'_>>) {
        let Region {
            area,
            state: frame,
            theme,
        } = region;

        let Some(index) = self._matches.get(self._selected).copied()
        else {
            let block = theme.panel(Panel {
                title: "Preview",
                focused: true,
            });
            let inner = block.inner(area);
            frame.render_widget(block, area);
            frame.render_widget(
                Paragraph::new("No theme selected")
                    .style(theme.muted_style()),
                inner,
            );
            return;
        };

        let Some(palette) = self._catalog.palettes.get(index) else {
            return;
        };

        let name = tui::escape_control(&palette.name);
        let block = theme.panel(Panel {
            title: &name,
            focused: true,
        });
        let inner = block.inner(area);
        let hex = palette
            .colors
            .iter()
            .take(SWATCHES)
            .map(|rgb| format!("#{rgb:06X}"))
            .collect::<Vec<_>>()
            .join("  ");

        frame.render_widget(block, area);
        frame.render_widget(
            Paragraph::new(vec![
                _band(&palette.colors, inner.width),
                Line::from(hex),
            ]),
            inner,
        );
    }

    fn _footer(&self, region: Region<&mut Frame<'_>>) {
        let Region {
            area,
            state: frame,
            theme,
        } = region;

        let status = if self._matches.is_empty() {
            format!(
                "0/{}   No matches   Backspace edit   Esc close",
                self._catalog.palettes.len(),
            )
        } else {
            format!(
                "{}/{}   Enter apply   Type to search   Esc close",
                self._selected.saturating_add(1),
                self._matches.len(),
            )
        };

        frame.render_widget(
            Paragraph::new(status).style(theme.muted_style()),
            area,
        );
    }
}

fn _card(frame: &mut Frame<'_>, region: Region<Card<'_>>) {
    let Region { area, state, theme } = region;

    let name = tui::escape_control(&state.palette.name);
    let marker = if state.focused { "› " } else { "" };
    let active = if state.active { " · active" } else { "" };
    let title = format!("{marker}{name}{active}");

    let block = theme.panel(Panel {
        title: &title,
        focused: state.focused,
    });
    let inner = block.inner(area);

    frame.render_widget(block, area);
    frame.render_widget(
        Paragraph::new(_band(&state.palette.colors, inner.width)),
        inner,
    );
}

fn _band(colors: &[u32], width: u16) -> Line<'static> {
    let count = colors.len().min(SWATCHES).min(usize::from(width));
    let width = usize::from(width);

    let Some(base) = width.checked_div(count) else {
        return Line::default();
    };

    let remainder = width.checked_rem(count).unwrap_or_default();
    let spans: Vec<_> = colors
        .iter()
        .take(count)
        .enumerate()
        .map(|(index, &rgb)| {
            let cells =
                base.saturating_add(usize::from(index < remainder));
            let [_, red, green, blue] = rgb.to_be_bytes();

            Span::styled(
                " ".repeat(cells),
                Style::new().bg(Color::Rgb(red, green, blue)),
            )
        })
        .collect();

    Line::from(spans)
}
