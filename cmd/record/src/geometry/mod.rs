mod error;

pub use error::Error;

use error::{
    CrossesMonitorsSnafu, DimensionsSnafu, EmptyOutputSnafu,
    EmptySnafu, OffsetSnafu, OverflowSnafu, RangeSnafu, TinySnafu,
    WidthSnafu,
};
use snafu::{OptionExt, ResultExt, ensure};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub size: Size,
}

// a pixel inside a captured frame
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: u32,
    pub y: u32,
}

// a logical position on the desktop or on a surface
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy)]
pub struct Mapping {
    pub logical: Rect,
    pub pixels: Size,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Transform {
    #[default]
    Normal,
    Rotate90,
    Rotate180,
    Rotate270,
    Flipped,
    Flipped90,
    Flipped180,
    Flipped270,
}

#[derive(Clone, Copy)]
struct Axis {
    logical: u32,
    physical: u32,
}

impl Size {
    pub fn fit_height(
        self,
        limit: Option<u32>,
    ) -> Result<Self, Error> {
        ensure!(self.width > 0 && self.height > 0, EmptySnafu);
        let height = limit.unwrap_or(self.height).min(self.height);
        let width = u64::from(self.width)
            .checked_mul(u64::from(height))
            .and_then(|value| {
                value.checked_div(u64::from(self.height))
            })
            .context(DimensionsSnafu)?;
        let width = u32::try_from(width).context(WidthSnafu)?;
        Ok(Self {
            width: width.max(1),
            height,
        })
    }

    pub const fn oriented(self, transform: Transform) -> Self {
        match transform {
            Transform::Rotate90
            | Transform::Rotate270
            | Transform::Flipped90
            | Transform::Flipped270 => Self {
                width: self.height,
                height: self.width,
            },
            Transform::Normal
            | Transform::Rotate180
            | Transform::Flipped
            | Transform::Flipped180 => self,
        }
    }
}

impl Rect {
    pub fn contains(self, other: Self) -> bool {
        let right = i64::from(self.x)
            .saturating_add(i64::from(self.size.width));
        let bottom = i64::from(self.y)
            .saturating_add(i64::from(self.size.height));
        let other_right = i64::from(other.x)
            .saturating_add(i64::from(other.size.width));
        let other_bottom = i64::from(other.y)
            .saturating_add(i64::from(other.size.height));
        other.x >= self.x
            && other.y >= self.y
            && other_right <= right
            && other_bottom <= bottom
    }

    pub fn pixels(self, mapping: Mapping) -> Result<Self, Error> {
        let Mapping { logical, pixels } = mapping;
        ensure!(logical.contains(self), CrossesMonitorsSnafu);
        let horizontal = Axis {
            logical: logical.size.width,
            physical: pixels.width,
        };
        let vertical = Axis {
            logical: logical.size.height,
            physical: pixels.height,
        };
        let x = _offset(self.x, logical.x)?;
        let y = _offset(self.y, logical.y)?;
        let left = horizontal._scale(x)?;
        let top = vertical._scale(y)?;
        let right = horizontal
            ._scale(x.saturating_add(u64::from(self.size.width)))?;
        let bottom = vertical
            ._scale(y.saturating_add(u64::from(self.size.height)))?;
        ensure!(right > left && bottom > top, TinySnafu);
        Ok(Self {
            x: i32::try_from(left).context(RangeSnafu)?,
            y: i32::try_from(top).context(RangeSnafu)?,
            size: Size {
                width: right.saturating_sub(left),
                height: bottom.saturating_sub(top),
            },
        })
    }
}

impl Axis {
    fn _scale(self, value: u64) -> Result<u32, Error> {
        let Self { logical, physical } = self;
        let scaled = value
            .checked_mul(u64::from(physical))
            .context(OverflowSnafu)?
            .checked_div(u64::from(logical))
            .context(EmptyOutputSnafu)?;
        u32::try_from(scaled).context(RangeSnafu)
    }
}

fn _offset(value: i32, origin: i32) -> Result<u64, Error> {
    let offset = i64::from(value).saturating_sub(i64::from(origin));
    u64::try_from(offset).context(OffsetSnafu)
}

#[cfg(test)]
#[path = "../../tests/unit/geometry.rs"]
mod tests;
