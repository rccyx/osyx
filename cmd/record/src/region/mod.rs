mod error;
mod events;
mod globals;
mod render;

pub use error::Error;

use crate::{
    geometry::{Mapping, Position, Rect, Size},
    media::Pixels,
};
use error::{
    ConnectSnafu, DispatchSnafu, FlushSnafu, PollSnafu, RangeSnafu,
    ReadSnafu, RegistrySnafu,
};
use nix::{
    errno::Errno,
    poll::{PollFd, PollFlags, poll},
};
use snafu::{IntoError, ResultExt};
use std::{
    io,
    os::fd::AsFd,
    sync::atomic::{AtomicBool, Ordering},
};
use wayland_client::{
    Connection, EventQueue,
    backend::{ReadEventsGuard, WaylandError},
    globals::registry_queue_init,
    protocol::{wl_shm::WlShm, wl_surface::WlSurface},
};
use wayland_protocols::{
    wp::cursor_shape::v1::client::{
        wp_cursor_shape_device_v1::WpCursorShapeDeviceV1,
        wp_cursor_shape_manager_v1::WpCursorShapeManagerV1,
    },
    xdg::shell::client::{
        xdg_surface::XdgSurface, xdg_toplevel::XdgToplevel,
    },
};

#[derive(Clone, Copy)]
pub struct Pick<'a> {
    pub pixels: &'a Pixels,
    pub output: Option<u32>,
    pub stop: &'a AtomicBool,
}

struct Selection {
    size: Size,
    pointer: Option<Position>,
    anchor: Option<Position>,
    done: bool,
    picked: Option<Rect>,
    configured: bool,
    redraw: bool,
    buffers: usize,
    cursor: Option<WpCursorShapeManagerV1>,
    shape: Option<WpCursorShapeDeviceV1>,
}

struct Preview<'a> {
    _connection: Connection,
    _queue: EventQueue<Selection>,
    _state: Selection,
    _source: &'a Pixels,
    _shm: WlShm,
    _surface: WlSurface,
    _xdg: XdgSurface,
    _toplevel: XdgToplevel,
}

pub fn pick(pick: Pick<'_>) -> Result<Option<Rect>, Error> {
    let Pick {
        pixels,
        output,
        stop,
    } = pick;
    let mut preview = Preview::open(pixels, output)?;
    preview._run(stop)
}

impl<'a> Preview<'a> {
    fn open(
        source: &'a Pixels,
        output: Option<u32>,
    ) -> Result<Self, Error> {
        let connection =
            Connection::connect_to_env().context(ConnectSnafu)?;
        let (globals, queue) =
            registry_queue_init::<Selection>(&connection)
                .context(RegistrySnafu)?;
        let handle = queue.handle();
        let registry = globals::Registry {
            globals: &globals,
            handle: &handle,
        };
        let globals::Bound {
            compositor,
            shm,
            wm,
            cursor,
        } = globals::bind(registry)?;
        let surface = compositor.create_surface(&handle, ());
        let xdg = wm.get_xdg_surface(&surface, &handle, ());
        let toplevel = xdg.get_toplevel(&handle, ());
        toplevel.set_app_id("record".into());
        toplevel.set_title("record".into());
        let monitor =
            output.and_then(|id| globals::output(registry, id));
        toplevel.set_fullscreen(monitor.as_ref());
        surface.commit();
        Ok(Self {
            _connection: connection,
            _queue: queue,
            _source: source,
            _shm: shm,
            _surface: surface,
            _xdg: xdg,
            _toplevel: toplevel,
            _state: Selection::new(source.size, cursor),
        })
    }

    fn _run(
        &mut self,
        stop: &AtomicBool,
    ) -> Result<Option<Rect>, Error> {
        while !self._state.done && !stop.load(Ordering::Relaxed) {
            self._tick()?;
        }
        let logical = Rect {
            x: 0,
            y: 0,
            size: self._state.size,
        };
        let pixels = self._source.size;
        let picked = self
            ._state
            .picked
            .map(|region| region.pixels(Mapping { logical, pixels }))
            .transpose()?;
        self._toplevel.destroy();
        self._xdg.destroy();
        self._surface.destroy();
        self._queue
            .roundtrip(&mut self._state)
            .context(DispatchSnafu)?;
        Ok(picked)
    }

    fn _tick(&mut self) -> Result<(), Error> {
        self._queue
            .dispatch_pending(&mut self._state)
            .context(DispatchSnafu)?;
        // two buffers in flight is enough, more only queues stale frames
        if self._state.configured
            && self._state.redraw
            && self._state.buffers < 2
        {
            self._draw()?;
        }
        self._queue.flush().context(FlushSnafu)?;
        let Some(guard) = self._queue.prepare_read() else {
            return Ok(());
        };
        let mut fds = [PollFd::new(
            self._connection.as_fd(),
            PollFlags::POLLIN,
        )];
        match poll(&mut fds, 50u16) {
            Ok(0) | Err(Errno::EINTR) => Ok(()),
            Ok(_) => _events(guard),
            Err(error) => Err(PollSnafu.into_error(error)),
        }
    }

    fn _draw(&mut self) -> Result<(), Error> {
        let size = self._state.size;
        let width = i32::try_from(size.width).context(RangeSnafu)?;
        let height =
            i32::try_from(size.height).context(RangeSnafu)?;
        let bytes = render::draw(
            self._source,
            render::Canvas {
                size,
                rect: self._state._rectangle(),
            },
        )?;
        let buffer = render::buffer(
            &self._shm,
            render::Buffer {
                size,
                bytes: &bytes,
                handle: &self._queue.handle(),
            },
        )?;
        self._surface.attach(Some(&buffer), 0, 0);
        self._surface.damage(0, 0, width, height);
        self._surface.commit();
        self._state.buffers = self._state.buffers.saturating_add(1);
        self._state.redraw = false;
        Ok(())
    }
}

impl Selection {
    const fn new(
        size: Size,
        cursor: Option<WpCursorShapeManagerV1>,
    ) -> Self {
        Self {
            size,
            pointer: None,
            anchor: None,
            done: false,
            picked: None,
            configured: false,
            redraw: false,
            buffers: 0,
            cursor,
            shape: None,
        }
    }

    fn _rectangle(&self) -> Option<Rect> {
        let anchor = self.anchor?;
        let pointer = self.pointer?;
        let size = Size {
            width: anchor.x.abs_diff(pointer.x),
            height: anchor.y.abs_diff(pointer.y),
        };
        if size.width == 0 || size.height == 0 {
            return None;
        }
        Some(Rect {
            x: anchor.x.min(pointer.x),
            y: anchor.y.min(pointer.y),
            size,
        })
    }
}

fn _events(guard: ReadEventsGuard) -> Result<(), Error> {
    match guard.read() {
        Ok(_) => Ok(()),
        // another reader drained the socket first
        Err(WaylandError::Io(error))
            if error.kind() == io::ErrorKind::WouldBlock =>
        {
            Ok(())
        }
        Err(error) => Err(ReadSnafu.into_error(error)),
    }
}
