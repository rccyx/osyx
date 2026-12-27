use super::{
    State,
    error::{
        CopySnafu, EmptySnafu, Error, MemfdSnafu, PixelFormatSnafu,
        RangeSnafu, ResizeSnafu, StrideSnafu, TooLargeSnafu,
    },
};
use crate::geometry::Size;
use nix::sys::memfd::{MFdFlags, memfd_create};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    fs::File,
    os::{fd::AsFd, unix::fs::FileExt},
};
use wayland_client::{
    QueueHandle,
    protocol::{
        wl_buffer::WlBuffer,
        wl_shm::{Format, WlShm},
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spec {
    pub size: Size,
    pub stride: u32,
    pub format: Format,
}

pub struct Buffer {
    pub spec: Spec,
    pub proxy: WlBuffer,
    _file: File,
    _bytes: Vec<u8>,
}

#[derive(Clone, Copy)]
pub struct Allocation<'a> {
    pub spec: Spec,
    pub queue: &'a QueueHandle<State>,
}

const MAX_BYTES: u64 = 512 * 1024 * 1024;

impl Spec {
    pub const fn supported(self) -> bool {
        matches!(
            self.format,
            Format::Xrgb8888
                | Format::Argb8888
                | Format::Xbgr8888
                | Format::Abgr8888
        )
    }

    fn _len(self) -> Result<usize, Error> {
        ensure!(
            self.supported(),
            PixelFormatSnafu {
                format: self.format
            }
        );
        ensure!(
            self.size.width > 0 && self.size.height > 0,
            EmptySnafu
        );
        let row =
            self.size.width.checked_mul(4).context(StrideSnafu)?;
        ensure!(self.stride >= row, StrideSnafu);
        let len = u64::from(self.stride)
            .checked_mul(u64::from(self.size.height))
            .context(TooLargeSnafu)?;
        ensure!(len <= MAX_BYTES, TooLargeSnafu);
        usize::try_from(len).context(RangeSnafu)
    }
}

impl Buffer {
    pub fn new(
        shm: &WlShm,
        allocation: Allocation<'_>,
    ) -> Result<Self, Error> {
        let Allocation { spec, queue } = allocation;
        let len = spec._len()?;
        let pool_len = i32::try_from(len).context(RangeSnafu)?;
        let width =
            i32::try_from(spec.size.width).context(RangeSnafu)?;
        let height =
            i32::try_from(spec.size.height).context(RangeSnafu)?;
        let stride =
            i32::try_from(spec.stride).context(RangeSnafu)?;
        let fd = memfd_create(c"record-frame", MFdFlags::MFD_CLOEXEC)
            .context(MemfdSnafu)?;
        let file = File::from(fd);
        file.set_len(u64::try_from(len).context(RangeSnafu)?)
            .context(ResizeSnafu)?;
        let pool = shm.create_pool(file.as_fd(), pool_len, queue, ());
        let proxy = pool.create_buffer(
            0,
            width,
            height,
            stride,
            spec.format,
            queue,
            (),
        );
        pool.destroy();
        Ok(Self {
            spec,
            proxy,
            _file: file,
            _bytes: vec![0; len],
        })
    }

    pub fn bytes(&self) -> &[u8] {
        &self._bytes
    }

    pub fn read(&mut self) -> Result<(), Error> {
        self._file
            .read_exact_at(&mut self._bytes, 0)
            .context(CopySnafu)
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        self.proxy.destroy();
    }
}
