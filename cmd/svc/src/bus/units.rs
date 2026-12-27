use super::{
    Bus, Endpoint,
    error::{Error, FilesSnafu, UnitsSnafu},
};
use crate::model::{Stats, Unit, counter, epoch_us};
use snafu::ResultExt;
use std::{collections::BTreeMap, path::Path};
use zbus::OwnedObjectPath;

// these tuples are systemd wire signatures, not application records
type WireUnit = (
    String,
    String,
    String,
    String,
    String,
    String,
    OwnedObjectPath,
    u32,
    String,
    OwnedObjectPath,
);
type WireFile = (String, String);

const SUPPORTED: [&str; 3] = [".service", ".timer", ".socket"];

pub async fn list(bus: &Bus) -> Result<Vec<Unit>, Error> {
    let manager = bus.manager().await?;
    let loaded: Vec<WireUnit> =
        manager.call("ListUnits", &()).await.context(UnitsSnafu)?;
    let files: Vec<WireFile> = manager
        .call("ListUnitFiles", &())
        .await
        .context(FilesSnafu)?;
    let mut units = files
        .into_iter()
        .filter_map(_installed)
        .map(|unit| (unit.name.clone(), unit))
        .collect::<BTreeMap<_, _>>();
    for (name, description, load, active, sub, _, path, ..) in loaded
    {
        if !_supported(&name) {
            continue;
        }
        let unit = units.entry(name.clone()).or_insert_with(|| {
            Unit::installed(name, "not installed".into())
        });
        unit.description = description;
        unit.load = load;
        unit.active = active;
        unit.sub = sub;
        unit.path = Some(path);
        _sample(bus, unit).await;
    }
    Ok(units.into_values().collect())
}

fn _installed(file: WireFile) -> Option<Unit> {
    let (path, state) = file;
    let name = Path::new(&path)
        .file_name()?
        .to_str()
        .filter(|name| _supported(name))?
        .to_owned();
    let mut unit = Unit::installed(name, state);
    unit.file = Some(path);
    Some(unit)
}

// live stats are decoration on the list, so a unit that vanished
// between the listing and this read just keeps empty stats
async fn _sample(bus: &Bus, unit: &mut Unit) {
    let Some(path) = unit.path.clone() else {
        return;
    };
    if unit.active != "active" {
        return;
    }
    let timer = unit.extension() == "timer";
    let interface = match unit.extension() {
        "timer" => "org.freedesktop.systemd1.Timer",
        "service" => "org.freedesktop.systemd1.Service",
        _ => return,
    };
    let endpoint = Endpoint {
        path: path.as_str(),
        interface,
    };
    let Ok(props) = bus.properties(endpoint).await else {
        return;
    };
    if timer {
        unit.next = counter(&props, "NextElapseUSecRealtime")
            .filter(|stamp| *stamp > 0)
            .map(|stamp| {
                stamp.saturating_sub(epoch_us()) / 1_000_000
            });
    } else {
        unit.stats = Stats::read(&props);
    }
}

fn _supported(name: &str) -> bool {
    SUPPORTED.iter().any(|suffix| name.ends_with(suffix))
}
