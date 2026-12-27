use super::{
    error::{
        BufferSnafu, ConnectSnafu, ConnectStreamSnafu,
        DisconnectedSnafu, Error, FormatSnafu, GeometrySnafu,
        InitSnafu, ListenerSnafu, LoopSnafu, NoFramesSnafu, PodSnafu,
        RangeSnafu, StreamFailedSnafu, StreamSnafu, TruncatedSnafu,
        UnmappedSnafu, VideoFormatSnafu,
    },
    format,
};
use crate::{
    capture::{FrameLayout, Spec},
    geometry::{Size, Transform},
    media::Picture,
    source::Sender,
};
use ::pipewire as pw;
use pw::{
    main_loop::MainLoopRc,
    properties::properties,
    spa,
    stream::{StreamBox, StreamFlags, StreamState},
};
use snafu::{IntoError, OptionExt, ResultExt, ensure};
use spa::{
    param::{
        ParamType,
        video::{VideoFormat, VideoInfoRaw},
    },
    pod::Pod,
};
use std::{
    cell::RefCell,
    os::fd::OwnedFd,
    rc::Rc,
    sync::atomic::Ordering,
    time::{Duration, Instant},
};
use wayland_client::protocol::wl_shm::Format;

pub(super) struct Stream<'a> {
    pub fd: OwnedFd,
    pub node: u32,
    pub sender: Sender<'a>,
}

#[derive(Default)]
struct State {
    format: VideoInfoRaw,
    snapshot: Option<Snapshot>,
    error: Option<Error>,
}

// a frame copied out of the PipeWire buffer before it's returned
struct Snapshot {
    layout: FrameLayout,
    bytes: Vec<u8>,
}

#[derive(Clone, Copy)]
struct Change<'a> {
    id: u32,
    param: Option<&'a Pod>,
}

struct Pump<'a, 's> {
    mainloop: &'a MainLoopRc,
    stream: &'a StreamBox<'a>,
    state: &'a RefCell<State>,
    sender: Sender<'s>,
}

const TICK: Duration = Duration::from_millis(50);
const FIRST_FRAME: Duration = Duration::from_secs(10);
const MAX_BYTES: usize = 512 * 1024 * 1024;

pub(super) fn run(stream: Stream<'_>) -> Result<(), Error> {
    let Stream { fd, node, sender } = stream;
    pw::init();
    let mainloop = MainLoopRc::new(None).context(InitSnafu)?;
    let context = pw::context::ContextRc::new(&mainloop, None)
        .context(InitSnafu)?;
    let core = context.connect_fd(fd, None).context(ConnectSnafu)?;
    let stream = StreamBox::new(
        &core,
        "record",
        properties! {
            *pw::keys::MEDIA_TYPE => "Video",
            *pw::keys::MEDIA_CATEGORY => "Capture",
            *pw::keys::MEDIA_ROLE => "Screen",
        },
    )
    .context(StreamSnafu)?;
    let state = Rc::new(RefCell::new(State::default()));
    // dropping the listener would unregister both callbacks
    let _listener = stream
        .add_local_listener_with_user_data(Rc::clone(&state))
        .param_changed(|_, state, id, param| {
            _format(state, Change { id, param });
        })
        .process(|stream, state| _process(stream, state))
        .register()
        .context(ListenerSnafu)?;
    let bytes = format::pod()?;
    let mut params = [Pod::from_bytes(&bytes).context(PodSnafu)?];
    stream
        .connect(
            spa::utils::Direction::Input,
            Some(node),
            StreamFlags::AUTOCONNECT | StreamFlags::MAP_BUFFERS,
            &mut params,
        )
        .context(ConnectStreamSnafu)?;
    _pump(Pump {
        mainloop: &mainloop,
        stream: &stream,
        state: &state,
        sender,
    })
}

fn _pump(pump: Pump<'_, '_>) -> Result<(), Error> {
    let Pump {
        mainloop,
        stream,
        state,
        mut sender,
    } = pump;
    let start = Instant::now();
    let mut streaming = false;
    while !sender.stop.load(Ordering::Relaxed) {
        let count = mainloop
            .loop_()
            .iterate(pw::loop_::Timeout::Finite(TICK));
        ensure!(count >= 0, LoopSnafu { count });
        _health(stream, streaming)?;
        let Some(snapshot) = _take(state)? else {
            ensure!(
                streaming || start.elapsed() < FIRST_FRAME,
                NoFramesSnafu
            );
            continue;
        };
        streaming = true;
        let picture = Picture {
            layout: snapshot.layout,
            bytes: &snapshot.bytes,
        };
        if !sender.frame(picture)? {
            return Ok(());
        }
    }
    Ok(())
}

fn _health(
    stream: &StreamBox<'_>,
    streaming: bool,
) -> Result<(), Error> {
    match stream.state() {
        StreamState::Error(reason) => {
            StreamFailedSnafu { reason }.fail()
        }
        StreamState::Unconnected if streaming => {
            DisconnectedSnafu.fail()
        }
        // before the first frame the stream's still negotiating
        StreamState::Unconnected
        | StreamState::Connecting
        | StreamState::Paused
        | StreamState::Streaming => Ok(()),
    }
}

fn _take(state: &RefCell<State>) -> Result<Option<Snapshot>, Error> {
    let mut data = state.borrow_mut();
    if let Some(error) = data.error.take() {
        return Err(error);
    }
    Ok(data.snapshot.take())
}

// callbacks can't return errors, so they park them for the pump
fn _format(state: &RefCell<State>, change: Change<'_>) {
    let Change { id, param } = change;
    if id != ParamType::Format.as_raw() {
        return;
    }
    let Some(param) = param else {
        return;
    };
    let mut data = state.borrow_mut();
    if let Err(error) = data.format.parse(param) {
        data.error = Some(FormatSnafu.into_error(error));
    }
}

fn _process(stream: &pw::stream::Stream, state: &RefCell<State>) {
    let Some(mut buffer) = stream.dequeue_buffer() else {
        return;
    };
    let Some(data) = buffer.datas_mut().first_mut() else {
        return;
    };
    let mut state = state.borrow_mut();
    match _snapshot(&state.format, data) {
        Ok(Some(snapshot)) => state.snapshot = Some(snapshot),
        Ok(None) => {}
        Err(error) => state.error = Some(error),
    }
}

fn _snapshot(
    format: &VideoInfoRaw,
    data: &mut spa::buffer::Data,
) -> Result<Option<Snapshot>, Error> {
    let size = format.size();
    let chunk = data.chunk();
    let offset =
        usize::try_from(chunk.offset()).context(RangeSnafu)?;
    let length = usize::try_from(chunk.size()).context(RangeSnafu)?;
    if length == 0 {
        return Ok(None);
    }
    let stride = u32::try_from(chunk.stride()).context(RangeSnafu)?;
    let row = size.width.checked_mul(4).context(GeometrySnafu)?;
    ensure!(
        size.width > 0 && size.height > 0 && stride >= row,
        GeometrySnafu
    );
    let needed = usize::try_from(
        u64::from(stride)
            .saturating_mul(u64::from(size.height.saturating_sub(1)))
            .saturating_add(u64::from(row)),
    )
    .context(RangeSnafu)?;
    ensure!(needed <= length && needed <= MAX_BYTES, BufferSnafu);
    let end = offset.checked_add(needed).context(BufferSnafu)?;
    let format = _shm(format.format())?;
    let bytes = data
        .data()
        .context(UnmappedSnafu)?
        .get(offset..end)
        .context(TruncatedSnafu)?;
    let spec = Spec {
        size: Size {
            width: size.width,
            height: size.height,
        },
        stride,
        format,
    };
    Ok(Some(Snapshot {
        layout: FrameLayout {
            spec,
            transform: Transform::Normal,
            y_inverted: false,
        },
        bytes: bytes.to_vec(),
    }))
}

fn _shm(format: VideoFormat) -> Result<Format, Error> {
    match format {
        VideoFormat::BGRx => Ok(Format::Xrgb8888),
        VideoFormat::BGRA => Ok(Format::Argb8888),
        VideoFormat::RGBx => Ok(Format::Xbgr8888),
        VideoFormat::RGBA => Ok(Format::Abgr8888),
        format => VideoFormatSnafu { format }.fail(),
    }
}
