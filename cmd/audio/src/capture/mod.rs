//! bounded stereo pcm capture from explicitly selected devices.

mod devices;
mod error;
mod mix;

use crate::backend::Backend;
use error::{
    ConnectSourceSnafu, CreateStreamSnafu, DisconnectedSnafu,
    MicrophoneSnafu, NoInputSnafu, NoMonitorSnafu, ReadSnafu,
    ReleaseSnafu, StartupTimeoutSnafu, WrongSourceSnafu,
};
use mix::{Mixer, Queue};
use pulse::{
    callbacks::ListResult,
    def::BufferAttr,
    sample::{Format, Spec},
    stream::{FlagSet, PeekResult, State, Stream},
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    thread,
    time::{Duration, Instant},
};

pub use devices::{Device, DeviceKind, devices};
pub use error::Error;

#[derive(Default)]
pub struct Options {
    pub mic: Option<String>,
    pub desktop: Option<String>,
}

pub struct Capture {
    _streams: Vec<Input>,
    _backend: Backend,
    _mix: Mixer,
}

struct Input {
    _stream: Stream,
    _name: String,
}

pub const RATE: u32 = 48_000;
pub const CHANNELS: usize = 2;

const STARTUP: Duration = Duration::from_secs(5);

impl Capture {
    pub fn open(options: Options) -> Result<Self, Error> {
        let Options { mic, desktop } = options;
        ensure!(mic.is_some() || desktop.is_some(), NoInputSnafu);
        let mut backend = Backend::connect("record")?;
        let mut streams = Vec::new();
        if let Some(name) = mic {
            _check_microphone(&mut backend, &name)?;
            streams.push(Input::_open(&mut backend, &name)?);
        }
        if let Some(sink) = desktop {
            let name = _monitor(&mut backend, &sink)?;
            streams.push(Input::_open(&mut backend, &name)?);
        }
        let mix = Mixer::new(streams.len())?;
        let mut capture = Self {
            _streams: streams,
            _backend: backend,
            _mix: mix,
        };
        capture._await_ready()?;
        for input in &capture._streams {
            let name = &input._name;
            let device = input._stream.get_device_name();
            ensure!(
                device.as_deref() == Some(name.as_str()),
                WrongSourceSnafu { name }
            );
        }
        Ok(capture)
    }

    pub fn poll(&mut self) -> Result<(), Error> {
        self._backend.iterate()?;
        for (input, queue) in
            self._streams.iter_mut().zip(self._mix.queues())
        {
            input._read(queue)?;
        }
        Ok(())
    }

    pub fn start(&mut self) -> Result<Instant, Error> {
        self.poll()?;
        self._mix.reset();
        Ok(Instant::now())
    }

    /// emits only complete blocks due on the recording clock.
    pub fn read(
        &mut self,
        elapsed: Duration,
    ) -> Result<Option<Vec<i16>>, Error> {
        self._mix.read(elapsed)
    }

    /// emits the remaining samples up to the requested stop time.
    pub fn finish(
        &mut self,
        elapsed: Duration,
    ) -> Result<Option<Vec<i16>>, Error> {
        self._mix.finish(elapsed)
    }

    fn _await_ready(&mut self) -> Result<(), Error> {
        let start = Instant::now();
        while !self._streams.iter().all(Input::_ready) {
            ensure!(start.elapsed() < STARTUP, StartupTimeoutSnafu);
            self._backend.iterate()?;
            self._streams.iter().try_for_each(Input::_check)?;
            thread::sleep(Duration::from_millis(2));
        }
        Ok(())
    }
}

impl Input {
    fn _open(
        backend: &mut Backend,
        name: &str,
    ) -> Result<Self, Error> {
        let spec = Spec {
            format: Format::S16le,
            rate: RATE,
            channels: 2,
        };
        let buffer = BufferAttr {
            maxlength: 192_000,
            tlength: u32::MAX,
            prebuf: u32::MAX,
            minreq: u32::MAX,
            fragsize: 3840,
        };
        let mut stream = Stream::new(
            &mut backend.context,
            "record recording",
            &spec,
            None,
        )
        .context(CreateStreamSnafu)?;
        stream
            .connect_record(
                Some(name),
                Some(&buffer),
                FlagSet::ADJUST_LATENCY | FlagSet::DONT_MOVE,
            )
            .context(ConnectSourceSnafu { name })?;
        Ok(Self {
            _stream: stream,
            _name: name.to_owned(),
        })
    }

    fn _ready(&self) -> bool {
        self._stream.get_state() == State::Ready
    }

    fn _check(&self) -> Result<(), Error> {
        let state = self._stream.get_state();
        ensure!(
            !matches!(state, State::Failed | State::Terminated),
            DisconnectedSnafu
        );
        Ok(())
    }

    fn _read(&mut self, queue: &mut Queue) -> Result<(), Error> {
        self._check()?;
        if !self._ready() {
            return Ok(());
        }
        loop {
            match self._stream.peek().context(ReadSnafu)? {
                PeekResult::Empty => break,
                PeekResult::Hole(size) => queue.hole(size)?,
                PeekResult::Data(data) => queue.pcm(data)?,
            }
            self._stream.discard().context(ReleaseSnafu)?;
        }
        Ok(())
    }
}

fn _monitor(
    backend: &mut Backend,
    sink: &str,
) -> Result<String, Error> {
    let monitor = Rc::new(RefCell::new(None));
    let reply = Rc::clone(&monitor);
    let operation = backend
        .context
        .introspect()
        .get_sink_info_by_name(sink, move |item| {
            if let ListResult::Item(info) = item {
                *reply.borrow_mut() = info
                    .monitor_source_name
                    .as_deref()
                    .map(str::to_owned);
            }
        });
    backend.wait(operation)?;
    monitor.take().context(NoMonitorSnafu { sink })
}

// a monitor source would record the desktop instead of the microphone
fn _check_microphone(
    backend: &mut Backend,
    name: &str,
) -> Result<(), Error> {
    let valid = Rc::new(Cell::new(false));
    let reply = Rc::clone(&valid);
    let operation = backend
        .context
        .introspect()
        .get_source_info_by_name(name, move |item| {
            if let ListResult::Item(info) = item {
                reply.set(info.monitor_of_sink.is_none());
            }
        });
    backend.wait(operation)?;
    ensure!(valid.get(), MicrophoneSnafu { name });
    Ok(())
}
