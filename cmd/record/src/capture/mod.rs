mod buffer;
mod dispatch;
mod error;
mod ext;
mod output;
mod wait;
mod wlr;

pub use buffer::Spec;
pub use error::Error;

use crate::geometry::Transform;
use buffer::{Allocation, Buffer};
use error::{
    BindSnafu, ConnectSnafu, DispatchSnafu, ModeChangedSnafu,
    NoBufferSnafu, NoFrameSnafu, RegistrySnafu, UnsupportedBuffersSnafu,
    UnsupportedSnafu,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{sync::atomic::AtomicBool, time::Duration};
use wait::Wait;
use wayland_client::{
    Connection, EventQueue,
    globals::registry_queue_init,
    protocol::{wl_output::WlOutput, wl_shm::WlShm},
};
use wayland_protocols::ext::image_copy_capture::v1::client::{
    ext_image_copy_capture_session_v1::ExtImageCopyCaptureSessionV1,
};
use wayland_protocols_wlr::screencopy::v1::client::{
    zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1,
};

#[derive(Default)]
pub struct State {
    outputs: Vec<output::Output>,
    selected: Option<u32>,
    constraints: ext::Constraints,
    offer: wlr::Offer,
    outcome: Option<Result<(), Error>>,
    y_inverted: bool,
    transform: Transform,
    removed: bool,
}

pub struct Capture<'a> {
    _stop: &'a AtomicBool,
    _connection: Connection,
    _queue: EventQueue<State>,
    _state: State,
    _output: WlOutput,
    _shm: WlShm,
    _backend: Backend,
    _buffer: Option<Buffer>,
    _initial_transform: Transform,
    _last_layout: Option<FrameLayout>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameLayout {
    pub spec: Spec,
    pub transform: Transform,
    pub y_inverted: bool,
}

#[derive(Clone, Copy)]
pub struct Frame<'a> {
    pub layout: FrameLayout,
    pub bytes: &'a [u8],
}

#[derive(Clone)]
enum Backend {
    Ext(ExtImageCopyCaptureSessionV1),
    Wlr(ZwlrScreencopyManagerV1),
}

const TIMEOUT: Duration = Duration::from_secs(5);

impl<'a> Capture<'a> {
    pub fn open(stop: &'a AtomicBool) -> Result<Option<Self>, Error> {
        let connection =
            Connection::connect_to_env().context(ConnectSnafu)?;
        let (globals, mut queue) =
            registry_queue_init::<State>(&connection)
                .context(RegistrySnafu)?;
        let handle = queue.handle();
        let shm: WlShm =
            globals.bind(&handle, 1..=1, ()).context(BindSnafu {
                interface: "wl_shm",
            })?;
        let mut state = State {
            outputs: output::bind(&globals, &handle),
            ..State::default()
        };
        // the first roundtrip delivers the outputs, the second the
        // xdg-output details they ask for
        queue.roundtrip(&mut state).context(DispatchSnafu)?;
        queue.roundtrip(&mut state).context(DispatchSnafu)?;
        let selected = output::pick(&state.outputs)?;
        let proxy = selected.proxy.clone();
        let transform = selected.transform()?;
        state.selected = Some(selected.id);
        state.transform = transform;
        // screencopy is optional, it's only the fallback for ext capture
        let wlr: Option<ZwlrScreencopyManagerV1> =
            globals.bind(&handle, 1..=3, ()).ok();
        let backend = match ext::Managers::bind(&globals, &handle) {
            Some(managers) => {
                Backend::Ext(managers.session(ext::Target {
                    output: &proxy,
                    handle: &handle,
                }))
            }
            None => {
                Backend::Wlr(wlr.clone().context(UnsupportedSnafu)?)
            }
        };
        let mut capture = Self {
            _stop: stop,
            _connection: connection,
            _queue: queue,
            _state: state,
            _output: proxy,
            _shm: shm,
            _backend: backend,
            _buffer: None,
            _initial_transform: transform,
            _last_layout: None,
        };
        let ready = capture._negotiate(wlr)?;
        Ok(ready.then_some(capture))
    }

    pub const fn output_id(&self) -> Option<u32> {
        self._state.selected
    }

    pub fn next(&mut self) -> Result<bool, Error> {
        self._state.outcome = None;
        let ready = match self._backend.clone() {
            Backend::Ext(session) => self._ext_frame(&session)?,
            Backend::Wlr(manager) => self._wlr_frame(&manager)?,
        };
        if !ready {
            return Ok(false);
        }
        let buffer = self._buffer.as_mut().context(NoBufferSnafu)?;
        buffer.read()?;
        self._last_layout = Some(FrameLayout {
            spec: buffer.spec,
            transform: self._state.transform,
            y_inverted: self._state.y_inverted,
        });
        Ok(true)
    }

    pub fn frame(&self) -> Result<Frame<'_>, Error> {
        let buffer = self._buffer.as_ref().context(NoBufferSnafu)?;
        Ok(Frame {
            layout: self._last_layout.context(NoFrameSnafu)?,
            bytes: buffer.bytes(),
        })
    }

    // the ext session lists its buffer constraints before the first
    // frame, and when none of them work screencopy takes over
    fn _negotiate(
        &mut self,
        wlr: Option<ZwlrScreencopyManagerV1>,
    ) -> Result<bool, Error> {
        let Backend::Ext(session) = self._backend.clone() else {
            return Ok(true);
        };
        let ready = wait::until(
            self,
            Wait {
                check: |state| state.constraints.complete,
                timeout: Some(TIMEOUT),
            },
        )?;
        if !ready {
            return Ok(false);
        }
        if self._state.constraints.spec().is_some() {
            return Ok(true);
        }
        session.destroy();
        self._backend =
            Backend::Wlr(wlr.context(UnsupportedBuffersSnafu)?);
        Ok(true)
    }

    fn _allocate(&mut self, spec: Spec) -> Result<bool, Error> {
        if let Some(buffer) = &self._buffer {
            ensure!(buffer.spec == spec, ModeChangedSnafu);
            return Ok(false);
        }
        self._buffer = Some(Buffer::new(
            &self._shm,
            Allocation {
                spec,
                queue: &self._queue.handle(),
            },
        )?);
        Ok(true)
    }

    // only the first frame has a deadline, later ones wait for the
    // screen to change
    fn _wait_frame(&mut self) -> Result<bool, Error> {
        let timeout = self._last_layout.is_none().then_some(TIMEOUT);
        wait::until(
            self,
            Wait {
                check: |state| state.outcome.is_some(),
                timeout,
            },
        )
    }
}
