use super::{
    Error,
    error::{CanceledSnafu, NotDeviceSnafu, StdinSnafu},
};
use crate::{
    image::{self, Progress},
    storage::{
        self, Bus, FormatRequest, PrepareRequest, Table, bytes,
        permission,
    },
};
use clap::Args;
use snafu::{OptionExt, ResultExt, ensure};
use std::{io, path::PathBuf, sync::atomic::AtomicBool};

#[derive(Args)]
pub struct Flash {
    image: PathBuf,
    device: PathBuf,
    #[arg(long)]
    no_verify: bool,
    #[arg(long)]
    yes: bool,
}

#[derive(Args)]
pub struct Backup {
    device: PathBuf,
    image: PathBuf,
}

#[derive(Args)]
pub struct Format {
    device: PathBuf,
    #[arg(long = "fs", value_enum)]
    fs: storage::Format,
    #[arg(long, default_value = "")]
    label: String,
    #[arg(long)]
    yes: bool,
}

#[derive(Args)]
pub struct Prepare {
    device: PathBuf,
    #[arg(long = "fs", value_enum)]
    fs: storage::Format,
    #[arg(long, value_enum, default_value = "gpt")]
    table: Table,
    #[arg(long, default_value = "")]
    label: String,
    #[arg(long)]
    yes: bool,
}

struct Review<'a> {
    device: &'a PathBuf,
    yes: bool,
    text: String,
}

pub async fn flash(flash: Flash) -> Result<(), Error> {
    let drive = Bus::open()
        .await?
        .snapshot()
        .await?
        .drive(&flash.device)?
        .clone();
    _confirm(&Review {
        device: &flash.device,
        yes: flash.yes,
        text: format!(
            "Flash {} onto {} ({})? All existing data will be overwritten.",
            flash.image.display(),
            drive.name,
            bytes(drive.block.size)
        ),
    })?;
    permission::ask()?;
    Bus::open().await?.release(&drive.block).await?;
    let cancel = AtomicBool::new(false);
    let request = image::Flash {
        image: &flash.image,
        device: &drive.block,
        verify: !flash.no_verify,
    };
    let control = image::Control {
        cancel: &cancel,
        report: &mut _progress,
    };
    Ok(image::flash(request, control).await?)
}

pub async fn backup(backup: Backup) -> Result<(), Error> {
    let drive = Bus::open()
        .await?
        .snapshot()
        .await?
        .drive(&backup.device)?
        .clone();
    permission::ask()?;
    Bus::open().await?.release(&drive.block).await?;
    let cancel = AtomicBool::new(false);
    let request = image::Backup {
        device: &drive.block,
        image: &backup.image,
    };
    let control = image::Control {
        cancel: &cancel,
        report: &mut _progress,
    };
    Ok(image::backup(request, control).await?)
}

pub async fn format(format: Format) -> Result<(), Error> {
    let bus = Bus::open().await?;
    let volume =
        bus.snapshot().await?.volume(&format.device)?.clone();
    _confirm(&Review {
        device: &format.device,
        yes: format.yes,
        text: format!(
            "Format {} ({}) as {}? Existing files will be erased.",
            volume.name(),
            bytes(volume.size),
            format.fs.native()
        ),
    })?;
    bus.release(&volume).await?;
    bus.format(FormatRequest {
        target: &volume,
        format: format.fs,
        label: &format.label,
    })
    .await?;
    Ok(())
}

pub async fn prepare(prepare: Prepare) -> Result<(), Error> {
    let bus = Bus::open().await?;
    let drive = bus.snapshot().await?.drive(&prepare.device)?.clone();
    _confirm(&Review {
        device: &prepare.device,
        yes: prepare.yes,
        text: format!(
            "Repartition {} ({})? All partitions will be replaced.",
            drive.name,
            bytes(drive.block.size)
        ),
    })?;
    bus.release(&drive.block).await?;
    bus.prepare(PrepareRequest {
        format: FormatRequest {
            target: &drive.block,
            format: prepare.fs,
            label: &prepare.label,
        },
        table: prepare.table,
    })
    .await?;
    Ok(())
}

fn _confirm(review: &Review<'_>) -> Result<(), Error> {
    if review.yes {
        return Ok(());
    }
    let name = review
        .device
        .file_name()
        .context(NotDeviceSnafu {
            path: review.device,
        })?
        .to_string_lossy();
    eprintln!(
        "{}\nType {name} to confirm:",
        tui::escape_control(&review.text)
    );
    let mut input = String::new();
    io::stdin().read_line(&mut input).context(StdinSnafu)?;
    ensure!(input.trim() == name, CanceledSnafu);
    Ok(())
}

fn _progress(progress: Progress) {
    eprintln!(
        "{:?} {}/{}  {}/s",
        progress.phase,
        bytes(progress.done),
        bytes(progress.total),
        bytes(progress.rate)
    );
}
