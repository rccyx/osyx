use crate::{
    model::{
        self, Autoconnect, ConnectedShare, Device, DeviceAction,
        Network, NetworkTarget, Outcome, ProfileAction, Request,
        Snapshot, Ssid, validate_ssid,
    },
    prompt::Prompt,
    readout, tui,
    wireless::{self, Launch, Notice, View, Worker},
};
use args::{Action, Args, Power, Security};
use clap::Parser;
use error::{
    HiddenSecuritySnafu, NoSnapshotSnafu, NotFoundSnafu,
    RefreshSnafu, WriteSnafu,
};
use output::{confirm, devices, known, networks, qr, status};
use snafu::{IntoError, OptionExt, ResultExt, ensure};
use std::io::{self, Write};

pub use error::Error;

mod args;
mod error;
mod output;

struct Controller {
    _worker: Worker,
    _snapshot: Snapshot,
    _stale: Option<wireless::Error>,
    _device: Option<String>,
}

struct Connect {
    ssid: String,
    hidden: bool,
    security: Option<Security>,
}

struct Lookup {
    ssid: String,
    security: Option<Security>,
}

struct Forget {
    lookup: Lookup,
    yes: bool,
}

pub fn run() -> Result<(), Error> {
    let args = Args::parse();
    let Some(command) = args.command else {
        return Ok(tui::run(args.device, args.registry)?);
    };
    let view = match &command {
        Action::Status => View::Status(args.device.clone()),
        Action::Devices => View::Devices(args.device.clone()),
        Action::Scan
        | Action::Connect { .. }
        | Action::Disconnect
        | Action::On
        | Action::Off
        | Action::Known
        | Action::Forget { .. }
        | Action::Autoconnect { .. }
        | Action::Qr { .. } => View::Off,
    };
    let worker = Worker::start(Launch {
        view,
        registry: args.registry,
    })?;
    let snapshot = match worker.recv()? {
        Notice::Snapshot(snapshot) => snapshot?,
        Notice::Offline(error) => return Err(error.into()),
        Notice::Prompt(_) | Notice::Finished(_) => {
            return NoSnapshotSnafu.fail();
        }
    };
    let mut controller = Controller {
        _worker: worker,
        _snapshot: snapshot,
        _stale: None,
        _device: args.device,
    };
    controller._run(command)
}

impl Controller {
    fn _run(&mut self, action: Action) -> Result<(), Error> {
        match action {
            Action::Status => {
                status(&self._snapshot, self._device.as_deref())
            }
            Action::Known => known(&self._snapshot),
            Action::Devices => {
                devices(&self._snapshot, self._interface()?)
            }
            Action::Scan => {
                let device = self._interface()?.clone();
                self._scan(&device)?;
                networks(&self._snapshot, &device)
            }
            Action::Connect {
                ssid,
                hidden,
                security,
            } => self._connect(Connect {
                ssid,
                hidden,
                security,
            }),
            Action::Forget {
                ssid,
                security,
                yes,
            } => {
                let lookup = Lookup { ssid, security };
                self._forget(Forget { lookup, yes })
            }
            Action::Autoconnect {
                ssid,
                security,
                power,
            } => {
                let known =
                    self._saved(&Lookup { ssid, security })?;
                let enabled = matches!(power, Power::On);
                let change = Autoconnect { known, enabled };
                self._execute(Request::Profile(
                    ProfileAction::Autoconnect(change),
                ))
            }
            Action::Disconnect => {
                self._device(DeviceAction::Disconnect(None))
            }
            Action::On => self._device(DeviceAction::Power(true)),
            Action::Off => self._device(DeviceAction::Power(false)),
            Action::Qr { state_dir } => {
                self._device(DeviceAction::Share(ConnectedShare {
                    selected: None,
                    directory: state_dir,
                }))
            }
        }
    }

    fn _forget(&mut self, forget: Forget) -> Result<(), Error> {
        let Forget { lookup, yes } = forget;
        let known = self._saved(&lookup)?;
        let title = format!(
            concat!(
                "Forget {} ({})? This removes the Wi-Fi profile and ",
                "credentials and may disconnect an active connection.",
            ),
            ::tui::escape_control(&known.name),
            ::tui::escape_control(known.security.as_str()),
        );
        if !yes && !confirm(&title)? {
            return Ok(());
        }
        self._execute(Request::Profile(ProfileAction::Forget(known)))
    }

    fn _saved(&self, lookup: &Lookup) -> Result<model::Known, Error> {
        let security = lookup.security.map(model::Security::from);
        let target = Ssid {
            name: &lookup.ssid,
            security: security.as_ref(),
        };
        Ok(self._snapshot.saved(target)?.clone())
    }

    fn _connect(&mut self, connect: Connect) -> Result<(), Error> {
        validate_ssid(&connect.ssid)?;
        let device = self._interface()?.clone();
        if connect.hidden {
            ensure!(connect.security.is_none(), HiddenSecuritySnafu);
            let action = DeviceAction::Hidden(connect.ssid);
            return self._execute(Request::Device {
                device: Box::new(device),
                action,
            });
        }
        let security = connect.security.map(model::Security::from);
        let target = NetworkTarget {
            device: &device,
            ssid: Ssid {
                name: &connect.ssid,
                security: security.as_ref(),
            },
        };
        let network = self._find_network(&target)?;
        if network.connected && network.known.is_some() {
            let name = ::tui::escape_control(&network.name);
            return writeln!(
                io::stdout(),
                "Already connected to {name}"
            )
            .context(WriteSnafu);
        }
        let action = DeviceAction::Connect(network);
        self._execute(Request::Device {
            device: Box::new(device),
            action,
        })
    }

    fn _find_network(
        &mut self,
        target: &NetworkTarget<'_>,
    ) -> Result<Network, Error> {
        if let Some(network) = self._snapshot.network(target)? {
            return Ok(network.clone());
        }
        self._scan(target.device)?;
        let network = self._snapshot.network(target)?;
        network.cloned().context(NotFoundSnafu)
    }

    fn _scan(&mut self, device: &Device) -> Result<(), Error> {
        let device = device.clone();
        let action = DeviceAction::Scan;
        self._execute(Request::Device {
            device: Box::new(device),
            action,
        })?;
        if let Some(error) = self._stale.take() {
            return Err(RefreshSnafu.into_error(error));
        }
        Ok(())
    }

    fn _device(&mut self, action: DeviceAction) -> Result<(), Error> {
        let device = self._interface()?.clone();
        self._execute(Request::Device {
            device: Box::new(device),
            action,
        })
    }

    fn _interface(&self) -> Result<&Device, Error> {
        Ok(self._snapshot.device(self._device.as_deref())?)
    }

    fn _execute(&mut self, request: Request) -> Result<(), Error> {
        let scan = matches!(
            request,
            Request::Device {
                action: DeviceAction::Scan,
                ..
            }
        );
        self._worker.submit(request)?;
        let outcome = loop {
            match self._worker.recv()? {
                Notice::Offline(error) => return Err(error.into()),
                Notice::Snapshot(snapshot) => self._observe(snapshot),
                Notice::Prompt(prompt) => self._prompt(prompt)?,
                Notice::Finished(outcome) => break outcome?,
            }
        };
        _report(&outcome)?;
        if scan {
            return Ok(());
        }
        let Some(error) = &self._stale else {
            return Ok(());
        };
        let message =
            ::tui::escape_control(&::tui::error_chain(error));
        writeln!(
            io::stderr(),
            "net: refreshed state unavailable: {message}"
        )
        .context(WriteSnafu)
    }

    fn _observe(
        &mut self,
        snapshot: Result<Snapshot, wireless::Error>,
    ) {
        match snapshot {
            Ok(snapshot) => {
                self._snapshot = snapshot;
                self._stale = None;
            }
            Err(error) => self._stale = Some(error),
        }
    }

    fn _prompt(&mut self, prompt: Prompt) -> Result<(), Error> {
        if !tui::answer(prompt)? {
            self._worker.cancel();
        }
        Ok(())
    }
}

fn _report(outcome: &Outcome) -> Result<(), Error> {
    if let Outcome::Qr(code) = outcome {
        return qr(code);
    }
    writeln!(io::stderr(), "{}", readout::outcome(outcome))
        .context(WriteSnafu)
}
