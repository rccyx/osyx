use super::error::{
    Error, OutsideSnafu, OverflowSnafu, RangeSnafu, TruncatedSnafu,
};
use crate::{
    capture::{FrameLayout, Spec},
    geometry::{Point, Rect, Size, Transform},
};
use snafu::{OptionExt, ResultExt, ensure};
use wayland_client::protocol::wl_shm::Format;

#[derive(Clone, Copy)]
pub struct Picture<'a> {
    pub layout: FrameLayout,
    pub bytes: &'a [u8],
}

pub struct Pixels {
    pub size: Size,
    pub bytes: Vec<u8>,
    pub rgba: bool,
}

struct Window<'a> {
    crop: Rect,
    bytes: &'a mut [u8],
    row: usize,
}

struct Line<'a> {
    target: &'a mut [u8],
    start: Point,
}

// maps a pixel of the oriented output back into the raw frame
#[derive(Clone, Copy)]
struct Orientation {
    size: Size,
    transform: Transform,
    inverted: bool,
}

impl Picture<'_> {
    pub fn pixels(
        self,
        region: Option<Rect>,
    ) -> Result<Pixels, Error> {
        let Spec { size, format, .. } = self.layout.spec;
        let bounds = Rect {
            x: 0,
            y: 0,
            size: size.oriented(self.layout.transform),
        };
        let crop = region.unwrap_or(bounds);
        ensure!(bounds.contains(crop), OutsideSnafu);
        let row = usize::try_from(crop.size.width)
            .context(RangeSnafu)?
            .checked_mul(4)
            .context(OverflowSnafu)?;
        let len = usize::try_from(crop.size.height)
            .context(RangeSnafu)?
            .checked_mul(row)
            .context(OverflowSnafu)?;
        let mut bytes = vec![0; len];
        let window = Window {
            crop,
            bytes: &mut bytes,
            row,
        };
        if self.layout.transform == Transform::Normal {
            self._rows(window)?;
        } else {
            self._remap(window)?;
        }
        Ok(Pixels {
            size: crop.size,
            bytes,
            rgba: matches!(
                format,
                Format::Xbgr8888 | Format::Abgr8888
            ),
        })
    }

    // an untransformed frame copies whole rows
    fn _rows(self, window: Window<'_>) -> Result<(), Error> {
        let Window { crop, bytes, row } = window;
        let origin = _origin(crop)?;
        let orientation = self._orientation();
        for (index, target) in bytes.chunks_exact_mut(row).enumerate()
        {
            let y = u32::try_from(index)
                .context(RangeSnafu)?
                .saturating_add(origin.y);
            let source =
                orientation._source(Point { x: origin.x, y });
            let offset = self._offset(source)?;
            target.copy_from_slice(
                self.bytes
                    .get(offset..offset.saturating_add(row))
                    .context(TruncatedSnafu)?,
            );
        }
        Ok(())
    }

    fn _remap(self, window: Window<'_>) -> Result<(), Error> {
        let Window { crop, bytes, row } = window;
        let origin = _origin(crop)?;
        for (index, target) in bytes.chunks_exact_mut(row).enumerate()
        {
            let y = u32::try_from(index)
                .context(RangeSnafu)?
                .saturating_add(origin.y);
            self._remap_row(Line {
                target,
                start: Point { x: origin.x, y },
            })?;
        }
        Ok(())
    }

    fn _remap_row(self, line: Line<'_>) -> Result<(), Error> {
        let Line { target, start } = line;
        let orientation = self._orientation();
        for (index, pixel) in target.chunks_exact_mut(4).enumerate() {
            let x = u32::try_from(index)
                .context(RangeSnafu)?
                .saturating_add(start.x);
            let source = orientation._source(Point { x, y: start.y });
            let offset = self._offset(source)?;
            pixel.copy_from_slice(
                self.bytes
                    .get(offset..offset.saturating_add(4))
                    .context(TruncatedSnafu)?,
            );
        }
        Ok(())
    }

    fn _offset(self, point: Point) -> Result<usize, Error> {
        let stride = usize::try_from(self.layout.spec.stride)
            .context(RangeSnafu)?;
        let x = usize::try_from(point.x).context(RangeSnafu)?;
        let y = usize::try_from(point.y).context(RangeSnafu)?;
        Ok(y.saturating_mul(stride)
            .saturating_add(x.saturating_mul(4)))
    }

    const fn _orientation(self) -> Orientation {
        Orientation {
            size: self.layout.spec.size,
            transform: self.layout.transform,
            inverted: self.layout.y_inverted,
        }
    }
}

impl Orientation {
    const fn _source(self, point: Point) -> Point {
        let rotated = self._rotate(point);
        if !self.inverted {
            return rotated;
        }
        Point {
            x: rotated.x,
            y: self
                .size
                .height
                .saturating_sub(1)
                .saturating_sub(rotated.y),
        }
    }

    const fn _rotate(self, point: Point) -> Point {
        let Point { x, y } = point;
        let right = self.size.width.saturating_sub(1);
        let bottom = self.size.height.saturating_sub(1);
        match self.transform {
            Transform::Normal => point,
            Transform::Rotate90 => Point {
                x: y,
                y: bottom.saturating_sub(x),
            },
            Transform::Rotate180 => Point {
                x: right.saturating_sub(x),
                y: bottom.saturating_sub(y),
            },
            Transform::Rotate270 => Point {
                x: right.saturating_sub(y),
                y: x,
            },
            Transform::Flipped => Point {
                x: right.saturating_sub(x),
                y,
            },
            Transform::Flipped90 => Point {
                x: right.saturating_sub(y),
                y: bottom.saturating_sub(x),
            },
            Transform::Flipped180 => Point {
                x,
                y: bottom.saturating_sub(y),
            },
            Transform::Flipped270 => Point { x: y, y: x },
        }
    }
}

fn _origin(crop: Rect) -> Result<Point, Error> {
    Ok(Point {
        x: u32::try_from(crop.x).context(RangeSnafu)?,
        y: u32::try_from(crop.y).context(RangeSnafu)?,
    })
}
