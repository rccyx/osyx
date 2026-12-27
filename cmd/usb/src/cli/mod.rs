mod error;
mod operations;
mod print;

use crate::{
    browser, screen,
    storage::{Bus, Mount, MountRequest},
};
use clap::{Parser, Subcommand};
use error::RuntimeSnafu;
use operations::{Backup, Flash, Format, Prepare};
use snafu::ResultExt;
use std::path::{Path, PathBuf};

pub use error::Error;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Omit device glyphs when the terminal font does not support them.
    #[arg(long, global = true)]
    no_icons: bool,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    List,
    Devices,
    Tree,
    Watch,
    Info {
        target: String,
    },
    Mount {
        device: PathBuf,
        #[arg(long)]
        readonly: bool,
    },
    Unmount {
        device: PathBuf,
    },
    Eject {
        device: PathBuf,
    },
    Browse {
        device: PathBuf,
    },
    Flash(Flash),
    Backup(Backup),
    Format(Format),
    Prepare(Prepare),
}

pub fn run() -> Result<(), Error> {
    let cli = Cli::parse();
    let icons = !cli.no_icons;
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context(RuntimeSnafu)?
        .block_on(_run(cli.command, icons))
}

// hardware commands never open the bus, so they work without UDisks2
async fn _run(
    command: Option<Command>,
    icons: bool,
) -> Result<(), Error> {
    let Some(command) = command else {
        return Ok(screen::run(icons).await?);
    };
    match command {
        Command::Devices => print::devices(false, icons),
        Command::Tree => print::devices(true, icons),
        Command::Watch => print::watch(),
        Command::Info { target } => print::info(&target).await,
        Command::List => print::list().await,
        Command::Mount { device, readonly } => {
            _mount(&device, readonly).await
        }
        Command::Unmount { device } => _unmount(&device).await,
        Command::Eject { device } => _eject(&device).await,
        Command::Browse { device } => _browse(&device).await,
        Command::Flash(flash) => operations::flash(flash).await,
        Command::Backup(backup) => operations::backup(backup).await,
        Command::Format(format) => operations::format(format).await,
        Command::Prepare(prepare) => {
            operations::prepare(prepare).await
        }
    }
}

async fn _mount(device: &Path, readonly: bool) -> Result<(), Error> {
    let bus = Bus::open().await?;
    let storage = bus.snapshot().await?;
    let target = storage.volume(device)?;
    let path = bus.mount(MountRequest { target, readonly }).await?;
    print::lines(vec![path])
}

async fn _unmount(device: &Path) -> Result<(), Error> {
    let bus = Bus::open().await?;
    let storage = bus.snapshot().await?;
    Ok(bus.unmount(storage.volume(device)?).await?)
}

async fn _eject(device: &Path) -> Result<(), Error> {
    let bus = Bus::open().await?;
    let storage = bus.snapshot().await?;
    let message = bus.eject(&storage.drive(device)?.block).await?;
    print::lines(vec![message])
}

async fn _browse(device: &Path) -> Result<(), Error> {
    let bus = Bus::open().await?;
    let storage = bus.snapshot().await?;
    let volume = storage.volume(device)?;
    if volume.mounts.is_empty() {
        bus.mount(MountRequest {
            target: volume,
            readonly: false,
        })
        .await?;
    }
    let storage = bus.snapshot().await?;
    let current = storage.volume(device)?;
    volume.same(current)?;
    Ok(browser::run(&Mount::open(current)?)?)
}
