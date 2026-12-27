use crate::{
    backend::Backend,
    model::{Recording, Snapshot, Target},
};
use error::{RestartFailedSnafu, RestartSnafu, SubscribeSnafu};
use pulse::{
    context::subscribe::InterestMaskSet, operation::Operation,
    volume::ChannelVolumes,
};
use snafu::{ResultExt, ensure};
use std::{
    cell::Cell, collections::HashMap, process::Command, rc::Rc,
};

mod commands;
mod controls;
mod devices;
mod error;
mod recording;
mod snapshot;
mod streams;

pub use error::Error;

pub struct Server {
    _backend: Backend,
    _dirty: Rc<Cell<bool>>,
    _volumes: HashMap<Target, ChannelVolumes>,
    _snapshot: Snapshot,
    _recording: recording::Test,
}

impl Server {
    pub fn connect() -> Result<Self, Error> {
        let mut server = Self {
            _backend: Backend::connect("audio")?,
            _dirty: Rc::new(Cell::new(true)),
            _volumes: HashMap::new(),
            _snapshot: Snapshot::default(),
            _recording: recording::Test::default(),
        };
        let dirty = Rc::clone(&server._dirty);
        server._backend.context.set_subscribe_callback(Some(
            Box::new(move |_, _, _| dirty.set(true)),
        ));
        let success = Rc::new(Cell::new(false));
        let reply = Rc::clone(&success);
        let operation = server._backend.context.subscribe(
            InterestMaskSet::SINK
                | InterestMaskSet::SOURCE
                | InterestMaskSet::SINK_INPUT
                | InterestMaskSet::SOURCE_OUTPUT
                | InterestMaskSet::SERVER
                | InterestMaskSet::CARD,
            move |ok| reply.set(ok),
        );
        server._wait(operation)?;
        ensure!(success.get(), SubscribeSnafu);
        Ok(server)
    }

    pub fn poll(&mut self) -> Result<Option<String>, Error> {
        self._iterate()?;
        let failure = self._recording.poll().err();
        Ok(failure.map(|error| ::tui::error_chain(&error)))
    }

    pub fn changed(&self) -> bool {
        self._dirty.replace(false)
    }

    pub fn recording(&self) -> Recording {
        self._recording.status()
    }

    fn _restart(&mut self) -> Result<String, Error> {
        self._recording.stop();
        let output = Command::new("systemctl")
            .args([
                "--user",
                "restart",
                "pipewire",
                "pipewire-pulse",
                "wireplumber",
            ])
            .output()
            .context(RestartSnafu)?;
        ensure!(
            output.status.success(),
            RestartFailedSnafu {
                stderr: String::from_utf8_lossy(&output.stderr)
                    .trim()
            }
        );
        *self = Self::connect()?;
        Ok("Audio services restarted".into())
    }

    fn _iterate(&mut self) -> Result<(), Error> {
        Ok(self._backend.iterate()?)
    }

    fn _wait<T: ?Sized>(
        &mut self,
        operation: Operation<T>,
    ) -> Result<(), Error> {
        Ok(self._backend.wait(operation)?)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self._recording.stop();
    }
}
