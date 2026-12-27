use super::{
    Capture, State, TIMEOUT,
    buffer::Spec,
    error::{CopyFailedSnafu, Error, NoBufferSnafu, NoShmSnafu},
    wait::{self, Wait},
};
use crate::geometry::Size;
use snafu::OptionExt;
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, WEnum, delegate_noop,
};
use wayland_protocols_wlr::screencopy::v1::client::{
    zwlr_screencopy_frame_v1::{
        self as frame, ZwlrScreencopyFrameV1,
    },
    zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1,
};

#[derive(Default)]
pub struct Offer {
    pub spec: Option<Spec>,
    pub complete: bool,
}

impl Capture<'_> {
    pub(super) fn _wlr_frame(
        &mut self,
        manager: &ZwlrScreencopyManagerV1,
    ) -> Result<bool, Error> {
        self._state.offer = Offer::default();
        self._state.transform = self._initial_transform;
        let frame = manager.capture_output(
            1,
            &self._output,
            &self._queue.handle(),
            (),
        );
        let copied = self._copy(&frame);
        frame.destroy();
        copied
    }

    fn _copy(
        &mut self,
        frame: &ZwlrScreencopyFrameV1,
    ) -> Result<bool, Error> {
        let offered = wait::until(
            self,
            Wait {
                check: |state| state.offer.complete,
                timeout: Some(TIMEOUT),
            },
        )?;
        if !offered {
            return Ok(false);
        }
        let spec = self._state.offer.spec.context(NoShmSnafu)?;
        self._allocate(spec)?;
        let buffer = self._buffer.as_ref().context(NoBufferSnafu)?;
        // damage tracking needs a previous frame in the buffer
        if self._last_layout.is_some() && frame.version() >= 2 {
            frame.copy_with_damage(&buffer.proxy);
        } else {
            frame.copy(&buffer.proxy);
        }
        self._wait_frame()
    }
}

impl Dispatch<ZwlrScreencopyFrameV1, ()> for State {
    fn event(
        state: &mut Self,
        frame: &ZwlrScreencopyFrameV1,
        event: frame::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            frame::Event::Buffer {
                format: WEnum::Value(format),
                width,
                height,
                stride,
            } => {
                state.offer.spec = Some(Spec {
                    size: Size { width, height },
                    stride,
                    format,
                });
                // version 3 lists every buffer type and ends with
                // buffer_done, older versions offer just this one
                state.offer.complete = frame.version() < 3;
            }
            frame::Event::BufferDone => state.offer.complete = true,
            frame::Event::Flags {
                flags: WEnum::Value(flags),
            } => {
                state.y_inverted =
                    flags.contains(frame::Flags::YInvert);
            }
            frame::Event::Ready { .. } => {
                state.outcome = Some(Ok(()));
            }
            frame::Event::Failed => {
                state.outcome = Some(CopyFailedSnafu.fail());
            }
            _ => {}
        }
    }
}

delegate_noop!(State: ignore ZwlrScreencopyManagerV1);
