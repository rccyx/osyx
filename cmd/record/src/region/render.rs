use super::{
    Selection,
    error::{
        CanvasSnafu, Error, MemfdSnafu, PixelSnafu, RangeSnafu,
        TooLargeSnafu, WriteSnafu,
    },
};
use crate::{
    geometry::{Rect, Size},
    media::Pixels,
};
use nix::sys::memfd::{MFdFlags, memfd_create};
use snafu::{OptionExt, ResultExt, ensure};
use std::{fs::File, io::Write, os::fd::AsFd};
use wayland_client::{
    QueueHandle,
    protocol::{
        wl_buffer::WlBuffer,
        wl_shm::{Format, WlShm},
    },
};

#[derive(Clone, Copy)]
pub struct Canvas {
    pub size: Size,
    pub rect: Option<Rect>,
}

#[derive(Clone, Copy)]
pub(super) struct Buffer<'a> {
    pub size: Size,
    pub bytes: &'a [u8],
    pub handle: &'a QueueHandle<Selection>,
}

struct Line<'a> {
    source: &'a Pixels,
    canvas: Canvas,
    pixels: &'a mut [u8],
    y: usize,
}

// scales a canvas coordinate to the preview frame
#[derive(Clone, Copy)]
struct Axis {
    canvas: u32,
    frame: u32,
}

#[derive(Clone, Copy)]
struct Texel {
    channels: [u8; 3],
    rgba: bool,
    inside: bool,
}

const MAX_BYTES: usize = 512 * 1024 * 1024;

pub fn draw(
    source: &Pixels,
    canvas: Canvas,
) -> Result<Vec<u8>, Error> {
    let Canvas { size, .. } = canvas;
    ensure!(size.width > 0 && size.height > 0, CanvasSnafu);
    let row = usize::try_from(size.width)
        .context(RangeSnafu)?
        .checked_mul(4)
        .context(TooLargeSnafu)?;
    let count = usize::try_from(size.height)
        .context(RangeSnafu)?
        .checked_mul(row)
        .context(TooLargeSnafu)?;
    ensure!(count <= MAX_BYTES, TooLargeSnafu);
    let mut bytes = vec![0; count];
    for (y, pixels) in bytes.chunks_exact_mut(row).enumerate() {
        _line(Line {
            source,
            canvas,
            pixels,
            y,
        })?;
    }
    Ok(bytes)
}

pub(super) fn buffer(
    shm: &WlShm,
    input: Buffer<'_>,
) -> Result<WlBuffer, Error> {
    let Buffer {
        size,
        bytes,
        handle,
    } = input;
    let len = i32::try_from(bytes.len()).context(RangeSnafu)?;
    let width = i32::try_from(size.width).context(RangeSnafu)?;
    let height = i32::try_from(size.height).context(RangeSnafu)?;
    let stride =
        size.width.checked_mul(4).context(TooLargeSnafu).and_then(
            |stride| i32::try_from(stride).context(RangeSnafu),
        )?;
    let mut file = File::from(
        memfd_create(c"record-selection", MFdFlags::MFD_CLOEXEC)
            .context(MemfdSnafu)?,
    );
    file.write_all(bytes).context(WriteSnafu)?;
    let pool = shm.create_pool(file.as_fd(), len, handle, ());
    let buffer = pool.create_buffer(
        0,
        width,
        height,
        stride,
        Format::Xrgb8888,
        handle,
        (),
    );
    pool.destroy();
    Ok(buffer)
}

fn _line(line: Line<'_>) -> Result<(), Error> {
    let Line {
        source,
        canvas,
        pixels,
        y,
    } = line;
    let Canvas { size, rect } = canvas;
    let horizontal = Axis {
        canvas: size.width,
        frame: source.size.width,
    };
    let vertical = Axis {
        canvas: size.height,
        frame: source.size.height,
    };
    let top = i32::try_from(y).context(RangeSnafu)?;
    let row = vertical
        ._map(y)?
        .saturating_mul(u64::from(source.size.width));
    for (x, pixel) in pixels.chunks_exact_mut(4).enumerate() {
        let offset = usize::try_from(
            row.saturating_add(horizontal._map(x)?).saturating_mul(4),
        )
        .context(RangeSnafu)?;
        let Some(&[first, green, third, _]) =
            source.bytes.get(offset..offset.saturating_add(4))
        else {
            return PixelSnafu.fail();
        };
        let point = Rect {
            x: i32::try_from(x).context(RangeSnafu)?,
            y: top,
            size: Size {
                width: 1,
                height: 1,
            },
        };
        pixel.copy_from_slice(&_shade(Texel {
            channels: [first, green, third],
            rgba: source.rgba,
            inside: rect.is_some_and(|rect| rect.contains(point)),
        }));
    }
    Ok(())
}

impl Axis {
    fn _map(self, position: usize) -> Result<u64, Error> {
        u64::try_from(position)
            .context(RangeSnafu)?
            .saturating_mul(u64::from(self.frame))
            .checked_div(u64::from(self.canvas))
            .context(CanvasSnafu)
    }
}

// the preview is XRGB, and everything outside the selection is dimmed
const fn _shade(texel: Texel) -> [u8; 4] {
    let Texel {
        channels: [first, green, third],
        rgba,
        inside,
    } = texel;
    let [blue, red] =
        if rgba { [third, first] } else { [first, third] };
    if inside {
        return [blue, green, red, 255];
    }
    [blue / 2, green / 2, red / 2, 255]
}
