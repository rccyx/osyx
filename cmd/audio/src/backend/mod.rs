mod error;

use error::{
    CancelledSnafu, ConnectSnafu, ConnectTimeoutSnafu, ContextSnafu,
    DisconnectedSnafu, LoopSnafu, LoopStoppedSnafu, MainloopSnafu,
    OperationTimeoutSnafu,
};
use pulse::{
    context::{Context, FlagSet, State},
    mainloop::standard::{IterateResult, Mainloop},
    operation::{Operation, State as OperationState},
};
use snafu::{IntoError, OptionExt, ResultExt, ensure};
use std::{
    thread,
    time::{Duration, Instant},
};

#[cfg(feature = "cli")]
use std::{cell::RefCell, rc::Rc};

pub use error::Error;

pub struct Backend {
    pub context: Context,
    _mainloop: Mainloop,
}

#[cfg(feature = "cli")]
#[derive(Default)]
pub struct Defaults {
    pub server: String,
    pub output: Option<String>,
    pub input: Option<String>,
}

const TIMEOUT: Duration = Duration::from_secs(5);

const TICK: Duration = Duration::from_millis(2);

impl Backend {
    pub fn connect(name: &str) -> Result<Self, Error> {
        let mainloop = Mainloop::new().context(MainloopSnafu)?;
        let mut context =
            Context::new(&mainloop, name).context(ContextSnafu)?;
        context
            .connect(None, FlagSet::NOFAIL, None)
            .context(ConnectSnafu)?;
        let mut backend = Self {
            context,
            _mainloop: mainloop,
        };
        let started = Instant::now();
        while backend.context.get_state() != State::Ready {
            ensure!(started.elapsed() < TIMEOUT, ConnectTimeoutSnafu);
            backend.iterate()?;
            thread::sleep(TICK);
        }
        Ok(backend)
    }

    pub fn iterate(&mut self) -> Result<(), Error> {
        match self._mainloop.iterate(false) {
            IterateResult::Success(_) => (),
            IterateResult::Err(error) => {
                return Err(LoopSnafu.into_error(error));
            }
            IterateResult::Quit(_) => return LoopStoppedSnafu.fail(),
        }
        let state = self.context.get_state();
        if matches!(state, State::Failed | State::Terminated) {
            let errno = self.context.errno();
            return Err(DisconnectedSnafu.into_error(errno));
        }
        Ok(())
    }

    // a failed or slow operation is cancelled so its callback never fires
    pub fn wait<T: ?Sized>(
        &mut self,
        mut operation: Operation<T>,
    ) -> Result<(), Error> {
        let settled = self._settle(&operation);
        if settled.is_err() {
            operation.cancel();
        }
        settled?;
        ensure!(
            operation.get_state() == OperationState::Done,
            CancelledSnafu
        );
        Ok(())
    }

    #[cfg(feature = "cli")]
    pub fn defaults(&mut self) -> Result<Defaults, Error> {
        let info = Rc::new(RefCell::new(Defaults::default()));
        let reply = Rc::clone(&info);
        let operation = self.context.introspect().get_server_info(
            move |server| {
                *reply.borrow_mut() = Defaults {
                    server: server
                        .server_name
                        .as_deref()
                        .unwrap_or("Audio server")
                        .to_owned(),
                    output: server
                        .default_sink_name
                        .as_deref()
                        .map(str::to_owned),
                    input: server
                        .default_source_name
                        .as_deref()
                        .map(str::to_owned),
                };
            },
        );
        self.wait(operation)?;
        Ok(info.take())
    }

    fn _settle<T: ?Sized>(
        &mut self,
        operation: &Operation<T>,
    ) -> Result<(), Error> {
        let started = Instant::now();
        while operation.get_state() == OperationState::Running {
            ensure!(
                started.elapsed() < TIMEOUT,
                OperationTimeoutSnafu
            );
            self.iterate()?;
            thread::sleep(TICK);
        }
        Ok(())
    }
}

impl Drop for Backend {
    fn drop(&mut self) {
        self.context.disconnect();
    }
}
