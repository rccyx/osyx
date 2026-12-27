use super::{
    Capture, State,
    buffer::Spec,
    error::{
        Error, FailedSnafu, NoBufferSnafu, NoFormatSnafu, RangeSnafu,
        StoppedSnafu,
    },
    output,
};
use crate::geometry::Size;
use snafu::{OptionExt, ResultExt};
use wayland_client::{
    Connection, Dispatch, QueueHandle, WEnum, delegate_noop,
    globals::GlobalList,
    protocol::{
        wl_output::{self, WlOutput},
        wl_shm::Format,
    },
};
use wayland_protocols::ext::{
    image_capture_source::v1::client::{
        ext_image_capture_source_v1::ExtImageCaptureSourceV1,
        ext_output_image_capture_source_manager_v1 as sources,
    },
    image_copy_capture::v1::client::{
        ext_image_copy_capture_frame_v1::{
            self as frame, ExtImageCopyCaptureFrameV1,
        },
        ext_image_copy_capture_manager_v1::{
            ExtImageCopyCaptureManagerV1, Options,
        },
        ext_image_copy_capture_session_v1::{
            self as session, ExtImageCopyCaptureSessionV1,
        },
    },
};

#[derive(Default)]
pub struct Constraints {
    pub size: Option<Size>,
    pub formats: Vec<Format>,
    pub complete: bool,
}

pub struct Managers {
    _copy: ExtImageCopyCaptureManagerV1,
    _sources: sources::ExtOutputImageCaptureSourceManagerV1,
}

#[derive(Clone, Copy)]
pub struct Target<'a> {
    pub output: &'a WlOutput,
    pub handle: &'a QueueHandle<State>,
}

// the order is the preference when several formats are offered
const FORMATS: [Format; 4] = [
    Format::Xrgb8888,
    Format::Argb8888,
    Format::Xbgr8888,
    Format::Abgr8888,
];

impl Constraints {
    pub fn spec(&self) -> Option<Spec> {
        let size = self.size?;
        let format = FORMATS
            .into_iter()
            .find(|format| self.formats.contains(format))?;
        Some(Spec {
            size,
            stride: size.width.checked_mul(4)?,
            format,
        })
    }

    // constraints arriving after done start a fresh batch
    fn _batch(&mut self) -> &mut Self {
        if self.complete {
            *self = Self::default();
        }
        self
    }
}

impl Managers {
    // both managers are optional, without them screencopy takes over
    pub fn bind(
        globals: &GlobalList,
        handle: &QueueHandle<State>,
    ) -> Option<Self> {
        Some(Self {
            _copy: globals.bind(handle, 1..=1, ()).ok()?,
            _sources: globals.bind(handle, 1..=1, ()).ok()?,
        })
    }

    pub fn session(
        self,
        target: Target<'_>,
    ) -> ExtImageCopyCaptureSessionV1 {
        let Target { output, handle } = target;
        let source = self._sources.create_source(output, handle, ());
        let session = self._copy.create_session(
            &source,
            Options::PaintCursors,
            handle,
            (),
        );
        source.destroy();
        session
    }
}

impl Capture<'_> {
    pub(super) fn _ext_frame(
        &mut self,
        session: &ExtImageCopyCaptureSessionV1,
    ) -> Result<bool, Error> {
        let spec =
            self._state.constraints.spec().context(NoFormatSnafu)?;
        let width =
            i32::try_from(spec.size.width).context(RangeSnafu)?;
        let height =
            i32::try_from(spec.size.height).context(RangeSnafu)?;
        let fresh = self._allocate(spec)?;
        let buffer = self._buffer.as_ref().context(NoBufferSnafu)?;
        let frame = session.create_frame(&self._queue.handle(), ());
        frame.attach_buffer(&buffer.proxy);
        // a new buffer has no previous contents to diff against
        if fresh {
            frame.damage_buffer(0, 0, width, height);
        }
        frame.capture();
        let ready = self._wait_frame();
        frame.destroy();
        ready
    }
}

impl State {
    fn _orient(&mut self, value: WEnum<wl_output::Transform>) {
        match output::transform(value) {
            Ok(transform) => self.transform = transform,
            Err(error) => self.outcome = Some(Err(error)),
        }
    }
}

impl Dispatch<ExtImageCopyCaptureSessionV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ExtImageCopyCaptureSessionV1,
        event: session::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            session::Event::BufferSize { width, height } => {
                state.constraints._batch().size =
                    Some(Size { width, height });
            }
            session::Event::ShmFormat {
                format: WEnum::Value(format),
            } => state.constraints._batch().formats.push(format),
            session::Event::Done => state.constraints.complete = true,
            session::Event::Stopped => {
                state.outcome = Some(StoppedSnafu.fail());
            }
            _ => {}
        }
    }
}

impl Dispatch<ExtImageCopyCaptureFrameV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ExtImageCopyCaptureFrameV1,
        event: frame::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            frame::Event::Transform { transform } => {
                state._orient(transform);
            }
            frame::Event::Ready if state.outcome.is_none() => {
                state.outcome = Some(Ok(()));
            }
            frame::Event::Failed { reason } => {
                state.outcome = Some(FailedSnafu { reason }.fail());
            }
            _ => {}
        }
    }
}

delegate_noop!(State: ignore ExtImageCaptureSourceV1);
delegate_noop!(State: ignore sources::ExtOutputImageCaptureSourceManagerV1);
delegate_noop!(State: ignore ExtImageCopyCaptureManagerV1);
