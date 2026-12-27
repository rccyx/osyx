use ratatui::layout::Rect;

pub struct Grid {
    _area: Rect,
    _columns: u16,
    _rows: u16,
    _first_row: usize,
}

pub const CARD_WIDTH: u16 = 25;
pub const CARD_HEIGHT: u16 = 3;

impl Grid {
    pub fn new(area: Rect, first_row: usize) -> Self {
        Self {
            _area: area,
            _columns: (area.width / CARD_WIDTH).clamp(1, 4),
            _rows: area.height / CARD_HEIGHT,
            _first_row: first_row,
        }
    }

    pub fn columns(&self) -> usize {
        usize::from(self._columns)
    }

    pub const fn is_empty(&self) -> bool {
        self._rows == 0
    }

    pub const fn first_row(&self) -> usize {
        self._first_row
    }

    // scrolls the least needed to keep the selected card on screen
    pub fn include(&mut self, selected: usize) {
        let row =
            selected.checked_div(self.columns()).unwrap_or_default();
        let oldest_visible = row
            .saturating_add(1)
            .saturating_sub(usize::from(self._rows));
        self._first_row = self._first_row.clamp(oldest_visible, row);
    }

    pub fn slots(&self) -> impl Iterator<Item = (usize, Rect)> + '_ {
        let cells = self._rows.saturating_mul(self._columns);
        (0..cells).map(move |cell| self._slot(cell))
    }

    fn _slot(&self, cell: u16) -> (usize, Rect) {
        let row = cell.checked_div(self._columns).unwrap_or_default();
        let column =
            cell.checked_rem(self._columns).unwrap_or_default();
        let width = self
            ._area
            .width
            .checked_div(self._columns)
            .unwrap_or_default();
        let index = self
            ._first_row
            .saturating_add(usize::from(row))
            .saturating_mul(self.columns())
            .saturating_add(usize::from(column));
        let area = Rect::new(
            self._area.x.saturating_add(column.saturating_mul(width)),
            self._area
                .y
                .saturating_add(row.saturating_mul(CARD_HEIGHT)),
            width,
            CARD_HEIGHT,
        );
        (index, area)
    }
}
