use super::{
    State,
    error::{
        EmptyMonitorSnafu, Error, NoMonitorSnafu, PositionSnafu,
        ScaleSnafu, SizeSnafu, TransformSnafu,
    },
};
use crate::geometry::{Position, Rect, Size, Transform};
use snafu::{OptionExt, ensure};
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, WEnum, delegate_noop,
    globals::GlobalList,
    protocol::wl_output::{self, WlOutput},
};
use wayland_protocols::xdg::xdg_output::zv1::client::{
    zxdg_output_manager_v1::ZxdgOutputManagerV1,
    zxdg_output_v1::{self, ZxdgOutputV1},
};

pub struct Output {
    pub id: u32,
    pub proxy: WlOutput,
    pub name: String,
    pub position: Option<Position>,
    pub logical_size: Option<Size>,
    pub mode: Option<Size>,
    pub scale: i32,
    pub orientation: WEnum<wl_output::Transform>,
}

// sorts the monitor holding the desktop origin first, then by name
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Rank<'a> {
    away: bool,
    name: &'a str,
    id: u32,
}

const ORIGIN: Rect = Rect {
    x: 0,
    y: 0,
    size: Size {
        width: 1,
        height: 1,
    },
};

impl Output {
    pub const fn new(proxy: WlOutput, id: u32) -> Self {
        Self {
            id,
            proxy,
            name: String::new(),
            position: None,
            logical_size: None,
            mode: None,
            scale: 1,
            orientation: WEnum::Value(wl_output::Transform::Normal),
        }
    }

    pub fn transform(&self) -> Result<Transform, Error> {
        transform(self.orientation)
    }

    pub fn bounds(&self) -> Result<Rect, Error> {
        let Position { x, y } =
            self.position.context(PositionSnafu)?;
        let size = match self.logical_size {
            Some(size) => size,
            None => self._scaled()?,
        };
        ensure!(size.width > 0 && size.height > 0, EmptyMonitorSnafu);
        Ok(Rect { x, y, size })
    }

    // without xdg-output the logical size is the mode over the scale
    fn _scaled(&self) -> Result<Size, Error> {
        let factor = self.scale;
        let scale = u32::try_from(factor)
            .ok()
            .context(ScaleSnafu { factor })?;
        let mode =
            self.mode.context(SizeSnafu)?.oriented(self.transform()?);
        Ok(Size {
            width: mode
                .width
                .checked_div(scale)
                .context(ScaleSnafu { factor })?,
            height: mode
                .height
                .checked_div(scale)
                .context(ScaleSnafu { factor })?,
        })
    }
}

pub fn bind(
    globals: &GlobalList,
    handle: &QueueHandle<State>,
) -> Vec<Output> {
    let outputs: Vec<Output> = globals
        .contents()
        .clone_list()
        .into_iter()
        .filter(|global| {
            global.interface == WlOutput::interface().name
        })
        .map(|global| {
            let proxy = globals.registry().bind(
                global.name,
                global.version.min(4),
                handle,
                global.name,
            );
            Output::new(proxy, global.name)
        })
        .collect();
    // xdg-output is optional, the scale fallback covers its absence
    let manager: Option<ZxdgOutputManagerV1> =
        globals.bind(handle, 1..=3, ()).ok();
    if let Some(manager) = manager {
        for output in &outputs {
            manager.get_xdg_output(&output.proxy, handle, output.id);
        }
    }
    outputs
}

pub fn pick(outputs: &[Output]) -> Result<&Output, Error> {
    outputs
        .iter()
        .filter(|output| output.bounds().is_ok())
        .min_by_key(|&output| _rank(output))
        .context(NoMonitorSnafu)
}

pub fn transform(
    value: WEnum<wl_output::Transform>,
) -> Result<Transform, Error> {
    use wl_output::Transform as Wayland;
    match value {
        WEnum::Value(Wayland::Normal) => Ok(Transform::Normal),
        WEnum::Value(Wayland::_90) => Ok(Transform::Rotate90),
        WEnum::Value(Wayland::_180) => Ok(Transform::Rotate180),
        WEnum::Value(Wayland::_270) => Ok(Transform::Rotate270),
        WEnum::Value(Wayland::Flipped) => Ok(Transform::Flipped),
        WEnum::Value(Wayland::Flipped90) => Ok(Transform::Flipped90),
        WEnum::Value(Wayland::Flipped180) => {
            Ok(Transform::Flipped180)
        }
        WEnum::Value(Wayland::Flipped270) => {
            Ok(Transform::Flipped270)
        }
        // the protocol enum is non exhaustive, so newer values land here
        WEnum::Value(_) | WEnum::Unknown(_) => {
            TransformSnafu { value }.fail()
        }
    }
}

fn _rank(output: &Output) -> Rank<'_> {
    let home =
        output.bounds().is_ok_and(|bounds| bounds.contains(ORIGIN));
    Rank {
        away: !home,
        name: &output.name,
        id: output.id,
    }
}

// a negative size never comes from a sane compositor, so it reads as
// no size yet and bounds() reports it
fn _size(width: i32, height: i32) -> Option<Size> {
    Some(Size {
        width: u32::try_from(width).ok()?,
        height: u32::try_from(height).ok()?,
    })
}

impl Dispatch<WlOutput, u32> for State {
    fn event(
        state: &mut Self,
        _: &WlOutput,
        event: wl_output::Event,
        id: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some(output) =
            state.outputs.iter_mut().find(|output| output.id == *id)
        else {
            return;
        };
        match event {
            wl_output::Event::Geometry {
                x, y, transform, ..
            } => {
                output.position = Some(Position { x, y });
                output.orientation = transform;
            }
            wl_output::Event::Mode {
                flags: WEnum::Value(flags),
                width,
                height,
                ..
            } if flags.contains(wl_output::Mode::Current) => {
                output.mode = _size(width, height);
            }
            wl_output::Event::Scale { factor } => {
                output.scale = factor;
            }
            wl_output::Event::Name { name } => output.name = name,
            _ => {}
        }
    }
}

impl Dispatch<ZxdgOutputV1, u32> for State {
    fn event(
        state: &mut Self,
        _: &ZxdgOutputV1,
        event: zxdg_output_v1::Event,
        id: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some(output) =
            state.outputs.iter_mut().find(|output| output.id == *id)
        else {
            return;
        };
        match event {
            zxdg_output_v1::Event::LogicalPosition { x, y } => {
                output.position = Some(Position { x, y });
            }
            zxdg_output_v1::Event::LogicalSize { width, height } => {
                output.logical_size = _size(width, height);
            }
            zxdg_output_v1::Event::Name { name } => {
                output.name = name;
            }
            _ => {}
        }
    }
}

delegate_noop!(State: ignore ZxdgOutputManagerV1);
