use super::Selection;
use crate::geometry::{Position, Size};
use wayland_client::{
    Connection, Dispatch, QueueHandle, WEnum, delegate_noop,
    globals::GlobalListContents,
    protocol::{
        wl_buffer::{self, WlBuffer},
        wl_compositor::WlCompositor,
        wl_keyboard::{self, WlKeyboard},
        wl_output::WlOutput,
        wl_pointer::{self, ButtonState, WlPointer},
        wl_registry::{self, WlRegistry},
        wl_seat::{self, WlSeat},
        wl_shm::WlShm,
        wl_shm_pool::WlShmPool,
        wl_surface::WlSurface,
    },
};
use wayland_protocols::{
    wp::cursor_shape::v1::client::{
        wp_cursor_shape_device_v1::{Shape, WpCursorShapeDeviceV1},
        wp_cursor_shape_manager_v1::WpCursorShapeManagerV1,
    },
    xdg::shell::client::{
        xdg_surface::{self, XdgSurface},
        xdg_toplevel::{self, XdgToplevel},
        xdg_wm_base::{self, XdgWmBase},
    },
};

#[derive(Clone, Copy)]
struct Surface {
    x: f64,
    y: f64,
}

#[derive(Clone, Copy)]
struct Entry {
    serial: u32,
    surface: Surface,
}

// linux input event codes
const ESCAPE: u32 = 1;
const LEFT: u32 = 272;
const RIGHT: u32 = 273;

impl Selection {
    const fn _configure(&mut self, size: Option<Size>) {
        let Some(size) = size else {
            return;
        };
        self.size = size;
        self.anchor = None;
        self.redraw = true;
    }

    fn _enter(&mut self, entry: Entry) {
        let Entry { serial, surface } = entry;
        if let Some(shape) = &self.shape {
            shape.set_shape(serial, Shape::Crosshair);
        }
        self.pointer = _position(self.size, surface);
    }

    fn _motion(&mut self, surface: Surface) {
        self.pointer = _position(self.size, surface);
        self.redraw = self.anchor.is_some();
    }

    const fn _press(&mut self) {
        self.anchor = self.pointer;
        self.redraw = true;
    }

    fn _release(&mut self) {
        self.picked = self._rectangle();
        self.done = self.picked.is_some();
        self.anchor = None;
        self.redraw = true;
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Selection {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<XdgWmBase, ()> for Selection {
    fn event(
        _: &mut Self,
        wm: &XdgWmBase,
        event: xdg_wm_base::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_wm_base::Event::Ping { serial } = event {
            wm.pong(serial);
        }
    }
}

impl Dispatch<XdgSurface, ()> for Selection {
    fn event(
        state: &mut Self,
        surface: &XdgSurface,
        event: xdg_surface::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_surface::Event::Configure { serial } = event {
            surface.ack_configure(serial);
            state.configured = true;
            state.redraw = true;
        }
    }
}

impl Dispatch<XdgToplevel, ()> for Selection {
    fn event(
        state: &mut Self,
        _: &XdgToplevel,
        event: xdg_toplevel::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            xdg_toplevel::Event::Configure {
                width, height, ..
            } => {
                state._configure(_size(width, height));
            }
            xdg_toplevel::Event::Close => state.done = true,
            _ => {}
        }
    }
}

impl Dispatch<WlBuffer, ()> for Selection {
    fn event(
        state: &mut Self,
        buffer: &WlBuffer,
        event: wl_buffer::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if matches!(event, wl_buffer::Event::Release) {
            buffer.destroy();
            state.buffers = state.buffers.saturating_sub(1);
        }
    }
}

impl Dispatch<WlSeat, ()> for Selection {
    fn event(
        state: &mut Self,
        seat: &WlSeat,
        event: wl_seat::Event,
        (): &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        let wl_seat::Event::Capabilities {
            capabilities: WEnum::Value(capabilities),
        } = event
        else {
            return;
        };
        if capabilities.contains(wl_seat::Capability::Pointer) {
            let pointer = seat.get_pointer(qh, ());
            state.shape = state
                .cursor
                .as_ref()
                .map(|cursor| cursor.get_pointer(&pointer, qh, ()));
        }
        if capabilities.contains(wl_seat::Capability::Keyboard) {
            seat.get_keyboard(qh, ());
        }
    }
}

impl Dispatch<WlKeyboard, ()> for Selection {
    fn event(
        state: &mut Self,
        _: &WlKeyboard,
        event: wl_keyboard::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_keyboard::Event::Key {
            key: ESCAPE,
            state: WEnum::Value(wl_keyboard::KeyState::Pressed),
            ..
        } = event
        {
            state.done = true;
        }
    }
}

impl Dispatch<WlPointer, ()> for Selection {
    fn event(
        state: &mut Self,
        _: &WlPointer,
        event: wl_pointer::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_pointer::Event::Enter {
                serial,
                surface_x,
                surface_y,
                ..
            } => state._enter(Entry {
                serial,
                surface: Surface {
                    x: surface_x,
                    y: surface_y,
                },
            }),
            wl_pointer::Event::Motion {
                surface_x,
                surface_y,
                ..
            } => state._motion(Surface {
                x: surface_x,
                y: surface_y,
            }),
            wl_pointer::Event::Button {
                button: LEFT,
                state: WEnum::Value(ButtonState::Pressed),
                ..
            } => state._press(),
            wl_pointer::Event::Button {
                button: LEFT,
                state: WEnum::Value(ButtonState::Released),
                ..
            } if state.anchor.is_some() => state._release(),
            wl_pointer::Event::Button {
                button: RIGHT,
                state: WEnum::Value(ButtonState::Pressed),
                ..
            } => state.done = true,
            _ => {}
        }
    }
}

// zero leaves the size to the client and negatives never happen, so
// both keep the current size
fn _size(width: i32, height: i32) -> Option<Size> {
    let width =
        u32::try_from(width).ok().filter(|width| *width > 0)?;
    let height =
        u32::try_from(height).ok().filter(|height| *height > 0)?;
    Some(Size { width, height })
}

// clamped to the surface first, and float casts saturate anyway
#[allow(clippy::cast_possible_truncation)]
fn _position(size: Size, surface: Surface) -> Option<Position> {
    let Surface { x, y } = surface;
    if !x.is_finite() || !y.is_finite() {
        return None;
    }
    Some(Position {
        x: x.clamp(0.0, f64::from(size.width)) as i32,
        y: y.clamp(0.0, f64::from(size.height)) as i32,
    })
}

delegate_noop!(Selection: ignore WlCompositor);
delegate_noop!(Selection: ignore WlOutput);
delegate_noop!(Selection: ignore WlSurface);
delegate_noop!(Selection: ignore WlShm);
delegate_noop!(Selection: ignore WlShmPool);
delegate_noop!(Selection: ignore WpCursorShapeManagerV1);
delegate_noop!(Selection: ignore WpCursorShapeDeviceV1);
