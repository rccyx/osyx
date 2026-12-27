use crate::{
    info::Field,
    kind::signal,
    model::{Adapter, Device, DeviceSelector, Snapshot},
    operation::{Action, Change, Outcome, Request},
    screen,
    worker::{Notice, Worker},
};
use args::{Args, Command};
use clap::Parser;
use error::{
    CanceledSnafu, StartupSnafu, UnsupportedSnafu, WriteSnafu,
};
use snafu::{ResultExt, ensure};
use std::io::{self, Write};

pub use error::Error;

mod args;
mod error;
mod prompt;

pub fn run() -> Result<(), Error> {
    let args = Args::parse();
    let Some(command) = args.command else {
        return Ok(screen::run(args.adapter)?);
    };
    let mut worker = Worker::start()?;
    let snapshot = match worker.receive()? {
        Notice::Snapshot(snapshot) => snapshot,
        Notice::Unavailable(error) => return Err(error.into()),
        _ => return StartupSnafu.fail(),
    };
    _command(
        &mut worker,
        Invocation {
            command,
            adapter: args.adapter.as_deref(),
            snapshot,
        },
    )
}

struct Invocation<'a> {
    command: Command,
    adapter: Option<&'a str>,
    snapshot: Snapshot,
}

fn _command(
    worker: &mut Worker,
    invocation: Invocation<'_>,
) -> Result<(), Error> {
    let Invocation {
        command,
        adapter,
        snapshot,
    } = invocation;
    let mut output = io::stdout().lock();
    if matches!(command, Command::Adapters) {
        return _adapters(&mut output, &snapshot);
    }
    let adapter = snapshot.adapter(adapter)?;
    let listing = Listing {
        snapshot: &snapshot,
        adapter,
    };
    match command {
        Command::Status => _status(&mut output, listing),
        Command::Paired => {
            let saved = listing.devices().filter(|d| d.saved());
            _print_devices(&mut output, saved)
        }
        Command::Scan { seconds } => {
            let request = Request {
                adapter: adapter.path.clone(),
                action: Action::Scan(seconds),
            };
            let Outcome::Scan(devices) = _execute(worker, request)?
            else {
                return Ok(());
            };
            _print_devices(&mut output, &devices)
        }
        command => {
            let select = Select {
                snapshot: &snapshot,
                adapter: &adapter.path,
            };
            let request = Request {
                adapter: adapter.path.clone(),
                action: _action(command, select)?,
            };
            _control(
                worker,
                Control {
                    request,
                    snapshot: &snapshot,
                    output: &mut output,
                },
            )
        }
    }
}

#[derive(Clone, Copy)]
struct Listing<'a> {
    snapshot: &'a Snapshot,
    adapter: &'a Adapter,
}

impl<'a> Listing<'a> {
    fn devices(self) -> impl Iterator<Item = &'a Device> {
        self.snapshot
            .devices
            .iter()
            .filter(move |d| d.target.adapter == self.adapter.path)
    }
}

fn _adapters(
    output: &mut impl Write,
    snapshot: &Snapshot,
) -> Result<(), Error> {
    for adapter in &snapshot.adapters {
        let Adapter {
            name,
            address,
            powered,
            ..
        } = adapter;
        writeln!(output, "{name}  {address}  {}", _on(*powered))
            .context(WriteSnafu)?;
    }
    Ok(())
}

fn _status(
    output: &mut impl Write,
    listing: Listing<'_>,
) -> Result<(), Error> {
    let adapter = listing.adapter;
    writeln!(
        output,
        "{}  {}  {}\nDiscoverable: {}\nPairable: {}",
        adapter.name,
        adapter.address,
        _on(adapter.powered),
        _on(adapter.visibility.discoverable),
        _on(adapter.visibility.pairable)
    )
    .context(WriteSnafu)?;
    _print_devices(output, listing.devices().filter(|d| d.connected))
}

fn _print_devices<'a>(
    output: &mut impl Write,
    devices: impl IntoIterator<Item = &'a Device>,
) -> Result<(), Error> {
    devices
        .into_iter()
        .try_for_each(|device| _print_device(output, device))
}

struct Control<'a, W> {
    request: Request,
    snapshot: &'a Snapshot,
    output: &'a mut W,
}

fn _control(
    worker: &mut Worker,
    control: Control<'_, impl Write>,
) -> Result<(), Error> {
    let Control {
        request,
        snapshot,
        output,
    } = control;
    if let Action::Device {
        target,
        change: Change::Info,
    } = &request.action
    {
        let device = snapshot.verify(target)?;
        _print_device(output, device)?;
        writeln!(
            output,
            "Type: {}\nPaired: {}\nTrusted: {}\nBlocked: {}",
            device.kind.label(),
            _on(device.paired),
            _on(device.security.trusted),
            _on(device.security.blocked)
        )
        .context(WriteSnafu)?;
    }
    let result = _execute(worker, request)?;
    if let Outcome::Info(info) = result {
        for Field { label, value } in info.fields {
            writeln!(
                output,
                "{label}: {}",
                tui::escape_control(&value)
            )
            .context(WriteSnafu)?;
        }
        for label in info.unavailable {
            writeln!(output, "{label}: unavailable")
                .context(WriteSnafu)?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Select<'a> {
    snapshot: &'a Snapshot,
    adapter: &'a str,
}

fn _action(
    command: Command,
    select: Select<'_>,
) -> Result<Action, Error> {
    let (device, change) = match command {
        Command::On => return Ok(Action::Power(true)),
        Command::Off => return Ok(Action::Power(false)),
        Command::Discoverable { state } => {
            return Ok(Action::Discoverable(state.enabled()));
        }
        Command::Pairable { state } => {
            return Ok(Action::Pairable(state.enabled()));
        }
        Command::Info { device } => (device, Change::Info),
        Command::Pair { device } => (device, Change::Pair),
        Command::Connect { device } => (device, Change::Connect),
        Command::Disconnect { device } => {
            (device, Change::Disconnect)
        }
        Command::Forget { device, yes } => {
            let found = select.snapshot.device(DeviceSelector {
                adapter: select.adapter,
                selector: &device,
            })?;
            let question = format!(
                "Forget {} ({})?",
                tui::escape_control(&found.name),
                found.target.address
            );
            ensure!(
                yes || prompt::confirm(&question)?,
                CanceledSnafu
            );
            (device, Change::Forget)
        }
        Command::Rename { device, name } => {
            (device, Change::Rename(name))
        }
        Command::Trust { device, state } => {
            (device, Change::Trust(state.enabled()))
        }
        Command::Block { device } => (device, Change::Block(true)),
        Command::Unblock { device } => (device, Change::Block(false)),
        _ => return UnsupportedSnafu.fail(),
    };
    Ok(Action::Device {
        target: select
            .snapshot
            .device(DeviceSelector {
                adapter: select.adapter,
                selector: &device,
            })?
            .target
            .clone(),
        change,
    })
}

fn _execute(
    worker: &mut Worker,
    request: Request,
) -> Result<Outcome, Error> {
    worker.submit(request)?;
    loop {
        match worker.receive()? {
            Notice::Snapshot(_) | Notice::DismissPrompt => {}
            Notice::Prompt(prompt) => prompt::answer(prompt)?,
            Notice::Unavailable(error) => return Err(error.into()),
            Notice::Finished(result) => return Ok(result?),
        }
    }
}

fn _print_device(
    output: &mut impl Write,
    device: &Device,
) -> Result<(), Error> {
    write!(
        output,
        "{}  {}  {}",
        device.target.address,
        tui::escape_control(&device.name),
        device.state()
    )
    .context(WriteSnafu)?;
    if let Some(battery) = device.battery {
        write!(output, "  {battery}%").context(WriteSnafu)?;
    }
    if !device.connected
        && let Some(rssi) = device.rssi
    {
        write!(output, "  {}", signal(rssi)).context(WriteSnafu)?;
    }
    writeln!(output).context(WriteSnafu)?;
    Ok(())
}

const fn _on(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}
