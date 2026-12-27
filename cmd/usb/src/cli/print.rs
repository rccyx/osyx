use super::{
    Error,
    error::{NoDeviceSnafu, PrintSnafu},
};
use crate::{
    hardware::{self, Device, icon},
    storage::{Bus, Drive, bytes},
};
use snafu::{OptionExt, ResultExt};
use std::{
    io::{self, Write},
    path::Path,
    time::Duration,
};

pub fn lines(lines: Vec<String>) -> Result<(), Error> {
    let mut out = io::stdout().lock();
    for line in lines {
        writeln!(out, "{}", tui::escape_control(&line))
            .context(PrintSnafu)?;
    }
    Ok(())
}

pub fn devices(tree: bool, icons: bool) -> Result<(), Error> {
    lines(
        hardware::list()?
            .iter()
            .filter(|device| tree || !device.root)
            .map(|device| {
                if tree {
                    return hardware::tree_label(device, icons);
                }
                format!(
                    "{}  {}{}  {} Mb/s",
                    device.id,
                    icon::prefix(device.icon(), icons),
                    device.name,
                    device.speed
                )
            })
            .collect(),
    )
}

pub fn watch() -> Result<(), Error> {
    let mut previous = hardware::list()?;
    loop {
        std::thread::sleep(Duration::from_secs(1));
        let current = hardware::list()?;
        let arrived = _missing(&current, &previous)
            .map(|device| format!("+ {} {}", device.id, device.name));
        let removed = _missing(&previous, &current)
            .map(|device| format!("- {} {}", device.id, device.name));
        lines(arrived.chain(removed).collect())?;
        previous = current;
    }
}

pub async fn info(target: &str) -> Result<(), Error> {
    if target.starts_with("/dev/") {
        let storage = Bus::open().await?.snapshot().await?;
        return lines(storage.target(Path::new(target))?.details());
    }
    let device = hardware::list()?
        .into_iter()
        .find(|device| device.id == target || device.name == target)
        .context(NoDeviceSnafu { target })?;
    lines(device.details())
}

pub async fn list() -> Result<(), Error> {
    let storage = Bus::open().await?.snapshot().await?;
    lines(storage.drives.iter().flat_map(_drive_lines).collect())
}

fn _drive_lines(drive: &Drive) -> Vec<String> {
    let mut lines = vec![format!(
        "{}   {}   {}",
        drive.block.device.display(),
        drive.name,
        bytes(drive.block.size)
    )];
    lines.extend(drive.volumes.iter().map(|volume| {
        format!(
            "  {}  {}  {}  {}",
            volume.device.display(),
            volume.filesystem,
            bytes(volume.size),
            if volume.mounts.is_empty() {
                "Unmounted"
            } else {
                "Mounted"
            }
        )
    }));
    lines
}

fn _missing<'a>(
    devices: &'a [Device],
    known: &'a [Device],
) -> impl Iterator<Item = &'a Device> {
    devices.iter().filter(|device| {
        !known.iter().any(|other| {
            other.id == device.id
                && other.vendor == device.vendor
                && other.product == device.product
        })
    })
}
