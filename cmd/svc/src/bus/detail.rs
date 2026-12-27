use super::{
    Bus, Endpoint,
    error::{
        Error, LoadSnafu, ProcessesSnafu, ReadSnafu, TemplateSnafu,
    },
};
use crate::model::{
    Detail, Properties, Stats, Unit, bytes, counter, duration,
    epoch_us, property,
};
use snafu::{OptionExt, ResultExt};
use std::{fs, iter};
use zbus::OwnedObjectPath;

// ExecStart is an array of compound records on the wire
type ExecCommand =
    (String, Vec<String>, bool, u64, u64, u64, u64, u32, i32, i32);

pub async fn read(bus: &Bus, unit: &Unit) -> Result<Detail, Error> {
    if unit.name.contains("@.") && unit.path.is_none() {
        return _template(unit);
    }
    let path = _path(bus, unit).await?;
    let props = bus
        .properties(Endpoint {
            path: path.as_str(),
            interface: "org.freedesktop.systemd1.Unit",
        })
        .await?;
    let mut detail = Detail {
        overview: _overview(unit, &props),
        dependencies: _dependencies(&props),
        files: _files(&props),
        processes: Vec::new(),
    };
    let extension = unit.extension();
    let interface = match extension {
        "service" => "org.freedesktop.systemd1.Service",
        "timer" => "org.freedesktop.systemd1.Timer",
        _ => "org.freedesktop.systemd1.Socket",
    };
    let extra = bus
        .properties(Endpoint {
            path: path.as_str(),
            interface,
        })
        .await?;
    match extension {
        "service" => _service(&mut detail, &extra),
        "timer" => _timer(&mut detail, &extra),
        _ => _socket(&mut detail, &extra),
    }
    if extension == "service" && unit.active == "active" {
        detail.processes = _processes(bus, unit).await?;
    }
    Ok(detail)
}

async fn _path(
    bus: &Bus,
    unit: &Unit,
) -> Result<OwnedObjectPath, Error> {
    if let Some(path) = &unit.path {
        return Ok(path.clone());
    }
    bus.manager()
        .await?
        .call("LoadUnit", &(unit.name.as_str(),))
        .await
        .context(LoadSnafu {
            name: unit.name.as_str(),
        })
}

fn _template(unit: &Unit) -> Result<Detail, Error> {
    let path = unit.file.as_ref().context(TemplateSnafu {
        name: unit.name.as_str(),
    })?;
    let content =
        fs::read_to_string(path).context(ReadSnafu { path })?;
    Ok(Detail {
        overview: vec![
            "Unit template".into(),
            format!("Startup: {}", unit.startup),
        ],
        files: iter::once(path.clone())
            .chain(content.lines().map(str::to_owned))
            .collect(),
        ..Detail::default()
    })
}

async fn _processes(
    bus: &Bus,
    unit: &Unit,
) -> Result<Vec<String>, Error> {
    let processes: Vec<(String, u32, String)> = bus
        .manager()
        .await?
        .call("GetUnitProcesses", &(unit.name.as_str(),))
        .await
        .context(ProcessesSnafu {
            name: unit.name.as_str(),
        })?;
    Ok(processes
        .into_iter()
        .map(|(group, pid, name)| {
            format!("{pid:>7}  {name}  {group}")
        })
        .collect())
}

fn _overview(unit: &Unit, props: &Properties) -> Vec<String> {
    let active = counter(props, "ActiveEnterTimestamp")
        .filter(|stamp| *stamp > 0);
    let uptime =
        active.filter(|_| unit.active == "active").map_or_else(
            || "-".into(),
            |stamp| {
                duration(epoch_us().saturating_sub(stamp) / 1_000_000)
            },
        );
    vec![
        unit.description.clone(),
        format!("{} · {}", unit.state(), unit.startup),
        format!("Load          {}", unit.load),
        format!("Uptime        {uptime}"),
        format!("CPU           {}", unit.stats.cpu()),
    ]
}

fn _service(detail: &mut Detail, props: &Properties) {
    let stats = Stats::read(props);
    detail.overview.extend([
        format!(
            "CPU time      {}",
            stats.cpu_time.map_or_else(
                || "-".into(),
                |ns| duration(ns / 1_000_000_000)
            )
        ),
        format!("Memory        {}", bytes(stats.memory)),
        format!("Peak memory   {}", bytes(stats.peak)),
        format!(
            "Tasks         {}",
            stats.tasks.map_or_else(|| "-".into(), |v| v.to_string())
        ),
        format!("Disk read     {}", bytes(stats.read)),
        format!("Disk written  {}", bytes(stats.written)),
    ]);
    for key in
        ["MainPID", "NRestarts", "ExecMainCode", "ExecMainStatus"]
    {
        if let Some(value) = property::<u32>(props, key) {
            detail.overview.push(format!("{key:<14}{value}"));
        } else if let Some(value) = property::<i32>(props, key) {
            detail.overview.push(format!("{key:<14}{value}"));
        }
    }
    for key in ["User", "Group", "Type", "Restart", "Result"] {
        if let Some(value) = property::<String>(props, key) {
            detail.overview.push(format!("{key:<14}{value}"));
        }
    }
    let commands = property::<Vec<ExecCommand>>(props, "ExecStart");
    for (_, args, ..) in commands.unwrap_or_default() {
        detail
            .overview
            .push(format!("Exec          {}", args.join(" ")));
    }
}

fn _timer(detail: &mut Detail, props: &Properties) {
    if let Some(next) = counter(props, "NextElapseUSecRealtime")
        .filter(|stamp| *stamp > 0)
    {
        detail.overview.push(format!(
            "Next in       {}",
            duration(next.saturating_sub(epoch_us()) / 1_000_000)
        ));
    }
    if let Some(last) =
        counter(props, "LastTriggerUSec").filter(|stamp| *stamp > 0)
    {
        detail.overview.push(format!(
            "Last run      {} ago",
            duration(epoch_us().saturating_sub(last) / 1_000_000)
        ));
    }
    for key in ["Unit", "Result"] {
        if let Some(value) = property::<String>(props, key) {
            detail.overview.push(format!("{key:<14}{value}"));
        }
    }
}

fn _socket(detail: &mut Detail, props: &Properties) {
    if let Some(listeners) =
        property::<Vec<(String, String)>>(props, "Listen")
    {
        for (kind, address) in listeners {
            detail.overview.push(format!("{kind:<14}{address}"));
        }
    }
}

fn _dependencies(props: &Properties) -> Vec<String> {
    let mut lines = Vec::new();
    for key in [
        "Requires",
        "Wants",
        "After",
        "Before",
        "RequiredBy",
        "WantedBy",
        "Triggers",
        "TriggeredBy",
    ] {
        if let Some(names) = property::<Vec<String>>(props, key)
            .filter(|names| !names.is_empty())
        {
            lines.push(key.into());
            lines.extend(
                names.into_iter().map(|name| format!("  {name}")),
            );
            lines.push(String::new());
        }
    }
    lines
}

fn _files(props: &Properties) -> Vec<String> {
    let paths = property::<String>(props, "FragmentPath")
        .filter(|path| !path.is_empty())
        .into_iter()
        .chain(
            property::<Vec<String>>(props, "DropInPaths")
                .unwrap_or_default(),
        );
    let mut lines = Vec::new();
    for path in paths {
        lines.push(path.clone());
        match fs::read_to_string(&path) {
            Ok(text) => lines.extend(text.lines().map(str::to_owned)),
            Err(error) => lines.push(format!("Can't read: {error}")),
        }
        lines.push(String::new());
    }
    lines
}
