use ratatui::layout::{Constraint, Layout, Position, Rect, Size};
use tui::graphics::Graphics;

pub(super) struct Geometry {
    pub header: Rect,
    pub grid: Rect,
    pub preview: Rect,
    pub status: Rect,
    pub footer: Rect,
    _tile: Size,
    _columns: usize,
    _rows: usize,
}

impl Geometry {
    pub(super) fn new(area: Rect, graphics: &Graphics) -> Self {
        let [header, body, status, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(2),
            Constraint::Length(1),
        ])
        .areas(area);
        let [grid, preview] = Layout::horizontal([
            Constraint::Percentage(65),
            Constraint::Percentage(35),
        ])
        .areas(body);
        let cell = graphics.pixels(Size::new(1, 1));
        let width = 180_u16
            .div_ceil(cell.width)
            .min(grid.width.saturating_sub(1))
            .max(1);
        let height = 180_u16
            .div_ceil(cell.height)
            .min(grid.height.saturating_sub(2))
            .max(1);
        let tile = Size::new(width, height);
        let columns = usize::from(
            grid.width
                .checked_div(width.saturating_add(1))
                .unwrap_or_default(),
        );
        let rows = usize::from(
            grid.height
                .checked_div(height.saturating_add(2))
                .unwrap_or_default(),
        );
        Self {
            header,
            grid,
            preview,
            status,
            footer,
            _tile: tile,
            _columns: columns,
            _rows: rows,
        }
    }

    pub(super) fn columns(&self) -> usize {
        self._columns.max(1)
    }

    pub(super) const fn capacity(&self) -> usize {
        self._columns.saturating_mul(self._rows)
    }

    pub(super) fn tile(&self, index: usize) -> Rect {
        let columns = self.columns();
        let col = u16::try_from(
            index.checked_rem(columns).unwrap_or_default(),
        )
        .unwrap_or_default();
        let row = u16::try_from(
            index.checked_div(columns).unwrap_or_default(),
        )
        .unwrap_or_default();
        Rect::new(
            self.grid.x.saturating_add(
                col.saturating_mul(
                    self._tile.width.saturating_add(1),
                ),
            ),
            self.grid.y.saturating_add(
                row.saturating_mul(
                    self._tile.height.saturating_add(2),
                ),
            ),
            self._tile.width,
            self._tile.height,
        )
    }

    pub(super) fn hit(&self, position: Position) -> Option<usize> {
        (0..self.capacity()).find(|index| {
            let mut tile = self.tile(*index);
            tile.height = tile.height.saturating_add(1);
            tile.contains(position)
        })
    }
}
