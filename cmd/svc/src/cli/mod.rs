use crate::{
    bus::{Bus, Request},
    journal,
    model::{Kind, Sample, Scope, Stats, Unit, bytes, unit_name},
    screen,
};
use clap::Parser;
use command::{Cli, Command, Inspect, Operation};
use error::{MissingSnafu, NameSnafu, PrintSnafu, RuntimeSnafu};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    io::{self, Write},
    time::{Duration, Instant},
};
use tokio::runtime::Runtime;

pub use error::Error;

mod command;
mod error;

struct Filter {
    kind: Kind,
    state: Option<String>,
}

enum Part {
    Overview,
    Dependencies,
    Files,
}

struct Show {
    unit: String,
    part: Part,
}

pub fn run() -> Result<(), Error> {
    let cli = Cli::parse();
    let scope = if cli.user { Scope::User } else { Scope::System };
    match cli.command {
        None => Ok(_runtime()?.block_on(screen::run(scope))?),
        Some(Command::Logs(query)) => {
            Ok(journal::cli(&query, scope)?)
        }
        Some(Command::DaemonReload) => {
            _runtime()?.block_on(_reload(scope))
        }
        Some(Command::Inspect(inspect)) => {
            _runtime()?.block_on(_inspect(inspect, scope))
        }
        Some(Command::Change(change)) => {
            _runtime()?.block_on(_change(change.operation(), scope))
        }
    }
}

fn _runtime() -> Result<Runtime, Error> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context(RuntimeSnafu)
}

async fn _reload(scope: Scope) -> Result<(), Error> {
    Ok(Bus::open(scope).await?.reload().await?)
}

async fn _change(
    operation: Operation,
    scope: Scope,
) -> Result<(), Error> {
    let Operation { unit, action } = operation;
    _validate(&unit)?;
    let bus = Bus::open(scope).await?;
    let request = Request {
        name: &unit_name(&unit),
        action,
    };
    Ok(bus.operate(request).await?)
}

async fn _inspect(
    inspect: Inspect,
    scope: Scope,
) -> Result<(), Error> {
    let bus = Bus::open(scope).await?;
    let show = |unit, part| Show { unit, part };
    match inspect {
        Inspect::List { kind, state } => {
            _list(&bus, Filter { kind, state }).await
        }
        Inspect::Failed => {
            let state = Some("failed".to_owned());
            let kind = Kind::Service;
            _list(&bus, Filter { kind, state }).await
        }
        Inspect::Timers => {
            let filter = Filter {
                kind: Kind::Timer,
                state: None,
            };
            _list(&bus, filter).await
        }
        Inspect::Status { unit } => {
            _detail(&bus, show(unit, Part::Overview)).await
        }
        Inspect::Stats { unit } => _stats(&bus, &unit).await,
        Inspect::Deps { unit } => {
            _detail(&bus, show(unit, Part::Dependencies)).await
        }
        Inspect::Cat { unit } => {
            _detail(&bus, show(unit, Part::Files)).await
        }
    }
}

async fn _list(bus: &Bus, filter: Filter) -> Result<(), Error> {
    let units = bus.units().await?;
    let lines = units
        .iter()
        .filter(|unit| _matches(unit, &filter))
        .map(|unit| {
            format!(
                "{:<36} {:<14} {:<15} {}",
                tui::escape_control(&unit.name),
                unit.state(),
                unit.startup,
                tui::escape_control(&unit.description)
            )
        });
    _print(lines)
}

fn _matches(unit: &Unit, filter: &Filter) -> bool {
    unit.name.ends_with(filter.kind.suffix())
        && filter.state.as_ref().is_none_or(|state| {
            state == &unit.active || state == &unit.startup
        })
}

async fn _detail(bus: &Bus, show: Show) -> Result<(), Error> {
    let unit = _find(bus, &show.unit).await?;
    let detail = bus.detail(&unit).await?;
    let lines = match show.part {
        Part::Overview => detail.overview,
        Part::Dependencies => detail.dependencies,
        Part::Files => detail.files,
    };
    _print(lines.iter().map(|line| tui::escape_control(line)))
}

async fn _stats(bus: &Bus, name: &str) -> Result<(), Error> {
    let before = _find(bus, name).await?;
    let start = Instant::now();
    tokio::time::sleep(Duration::from_secs(1)).await;
    let mut current = _find(bus, name).await?;
    current.stats.sample(Sample {
        previous: &before.stats,
        elapsed: start.elapsed(),
    });
    _print(_stat_lines(&current.stats))
}

fn _stat_lines(stats: &Stats) -> [String; 6] {
    let tasks =
        stats.tasks.map_or_else(|| "-".into(), |n| n.to_string());
    [
        format!("CPU: {}", stats.cpu()),
        format!("Memory: {}", bytes(stats.memory)),
        format!("Peak: {}", bytes(stats.peak)),
        format!("Read: {}", bytes(stats.read)),
        format!("Written: {}", bytes(stats.written)),
        format!("Tasks: {tasks}"),
    ]
}

// a reader that closes early, like head, has seen all it wanted, so a
// broken pipe ends the listing quietly instead of failing it
fn _print(
    lines: impl IntoIterator<Item = impl AsRef<str>>,
) -> Result<(), Error> {
    let mut output = io::stdout().lock();
    let written = lines
        .into_iter()
        .try_for_each(|line| writeln!(output, "{}", line.as_ref()));
    match written {
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => {
            Ok(())
        }
        written => written.context(PrintSnafu),
    }
}

async fn _find(bus: &Bus, name: &str) -> Result<Unit, Error> {
    _validate(name)?;
    let name = unit_name(name);
    bus.units()
        .await?
        .into_iter()
        .find(|unit| unit.name == name)
        .context(MissingSnafu { name })
}

fn _validate(name: &str) -> Result<(), Error> {
    ensure!(
        !name.is_empty()
            && !name.contains('/')
            && !name.contains('*')
            && !name.chars().any(char::is_control),
        NameSnafu { name }
    );
    Ok(())
}
