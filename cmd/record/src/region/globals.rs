use super::{
    Selection,
    error::{BindSnafu, Error},
};
use snafu::ResultExt;
use wayland_client::{
    Proxy, QueueHandle,
    globals::GlobalList,
    protocol::{
        wl_compositor::WlCompositor, wl_output::WlOutput,
        wl_seat::WlSeat, wl_shm::WlShm,
    },
};
use wayland_protocols::{
    wp::cursor_shape::v1::client::wp_cursor_shape_manager_v1 as shape,
    xdg::shell::client::xdg_wm_base::XdgWmBase,
};

pub struct Bound {
    pub compositor: WlCompositor,
    pub shm: WlShm,
    pub wm: XdgWmBase,
    pub cursor: Option<shape::WpCursorShapeManagerV1>,
}

#[derive(Clone, Copy)]
pub struct Registry<'a> {
    pub globals: &'a GlobalList,
    pub handle: &'a QueueHandle<Selection>,
}

pub fn bind(registry: Registry<'_>) -> Result<Bound, Error> {
    let Registry { globals, handle } = registry;
    let compositor: WlCompositor =
        globals.bind(handle, 1..=4, ()).context(BindSnafu {
            interface: "wl_compositor",
        })?;
    let shm: WlShm =
        globals.bind(handle, 1..=1, ()).context(BindSnafu {
            interface: "wl_shm",
        })?;
    let wm: XdgWmBase =
        globals.bind(handle, 1..=1, ()).context(BindSnafu {
            interface: "xdg_wm_base",
        })?;
    // the seat proxy lives in the queue and reports its devices there
    let _seat: WlSeat =
        globals.bind(handle, 1..=1, ()).context(BindSnafu {
            interface: "wl_seat",
        })?;
    // without cursor-shape the compositor keeps its default cursor
    let cursor = globals.bind(handle, 1..=1, ()).ok();
    Ok(Bound {
        compositor,
        shm,
        wm,
        cursor,
    })
}

// an unknown output id just leaves the fullscreen choice to the
// compositor
pub fn output(registry: Registry<'_>, id: u32) -> Option<WlOutput> {
    let Registry { globals, handle } = registry;
    let global = globals.contents().clone_list().into_iter().find(
        |global| {
            global.name == id
                && global.interface == WlOutput::interface().name
        },
    )?;
    Some(globals.registry().bind(
        global.name,
        global.version.min(4),
        handle,
        (),
    ))
}
