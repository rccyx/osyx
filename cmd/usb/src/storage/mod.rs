mod bus;
mod error;
mod format;
mod guard;
mod mount;
mod parse;
pub mod permission;
mod raw;

use nix::sys::statvfs::{FsFlags, statvfs};
use snafu::{OptionExt, ensure};
use std::{
    collections::HashMap,
    iter,
    path::{Path, PathBuf},
};
use zbus::{OwnedObjectPath, OwnedVariant, Variant};

use error::{IdentitySnafu, NotDriveSnafu, NotVolumeSnafu};

pub use bus::Bus;
pub use error::Error;
pub use format::{FormatRequest, PrepareRequest};
pub use guard::Mount;
pub use mount::MountRequest;
pub use raw::{ImageDevice, ImageRequest};

type Options<'a> = HashMap<&'a str, Variant<'a>>;
type Properties = HashMap<String, OwnedVariant>;
type Interfaces = HashMap<String, Properties>;
type Objects = HashMap<OwnedObjectPath, Interfaces>;

#[derive(Clone, Debug)]
pub struct Drive {
    pub object: OwnedObjectPath,
    pub name: String,
    pub serial: String,
    pub vendor: String,
    pub sibling: String,
    pub power_off: bool,
    pub block: Block,
    pub volumes: Vec<Block>,
    pub table: String,
}

#[derive(Clone, Debug)]
pub struct Block {
    pub object: OwnedObjectPath,
    pub device: PathBuf,
    pub number: u64,
    pub sequence: Option<u64>,
    pub size: u64,
    pub readonly: bool,
    pub system: bool,
    pub filesystem: String,
    pub label: String,
    pub uuid: String,
    pub mounts: Vec<PathBuf>,
    pub mountable: bool,
    pub kind: BlockKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Whole,
    Partition,
}

#[derive(Clone, Debug, Default)]
pub struct Storage {
    pub drives: Vec<Drive>,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum, PartialEq, Eq)]
pub enum Format {
    Fat32,
    Exfat,
    Ntfs,
    Ext4,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum, PartialEq, Eq)]
pub enum Table {
    Gpt,
    Mbr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Drive(PathBuf),
    Volume(PathBuf),
}

const DRIVE: &str = "org.freedesktop.UDisks2.Drive";
const BLOCK: &str = "org.freedesktop.UDisks2.Block";
const FS: &str = "org.freedesktop.UDisks2.Filesystem";
const PARTITION: &str = "org.freedesktop.UDisks2.Partition";
const TABLE: &str = "org.freedesktop.UDisks2.PartitionTable";

pub fn bytes(size: u64) -> String {
    for (factor, suffix) in [
        (1_000_000_000_000, "TB"),
        (1_000_000_000, "GB"),
        (1_000_000, "MB"),
        (1000, "KB"),
    ] {
        if size >= factor {
            return format!(
                "{}.{:01} {suffix}",
                size.checked_div(factor).unwrap_or_default(),
                size.checked_rem(factor)
                    .and_then(|rem| rem.checked_div(factor / 10))
                    .unwrap_or_default()
            );
        }
    }
    format!("{size} B")
}

impl Format {
    pub const fn native(self) -> &'static str {
        match self {
            Self::Fat32 => "vfat",
            Self::Exfat => "exfat",
            Self::Ntfs => "ntfs",
            Self::Ext4 => "ext4",
        }
    }
}

impl Table {
    pub const fn native(self) -> &'static str {
        match self {
            Self::Gpt => "gpt",
            Self::Mbr => "dos",
        }
    }
}

impl Storage {
    pub fn drive(&self, path: &Path) -> Result<&Drive, Error> {
        self.drives
            .iter()
            .find(|drive| drive.block.device == path)
            .context(NotDriveSnafu { path })
    }

    pub fn volume(&self, path: &Path) -> Result<&Block, Error> {
        self.drives
            .iter()
            .flat_map(|drive| &drive.volumes)
            .find(|volume| volume.device == path)
            .context(NotVolumeSnafu { path })
    }

    pub fn target(&self, path: &Path) -> Result<&Block, Error> {
        self.volume(path)
            .or_else(|_| self.drive(path).map(|drive| &drive.block))
    }

    pub fn rows(&self) -> Vec<Target> {
        self.drives
            .iter()
            .flat_map(|drive| {
                let volumes = drive.volumes.iter();
                iter::once(Target::Drive(drive.block.device.clone()))
                    .chain(volumes.map(_volume_target))
            })
            .collect()
    }
}

impl Block {
    pub fn same(&self, other: &Self) -> Result<(), Error> {
        ensure!(
            self.number == other.number
                && self.object == other.object
                && self.sequence.is_some()
                && self.sequence == other.sequence,
            IdentitySnafu {
                device: &self.device
            }
        );
        Ok(())
    }

    pub fn name(&self) -> String {
        if self.label.is_empty() {
            self.device.display().to_string()
        } else {
            self.label.clone()
        }
    }

    pub fn details(&self) -> Vec<String> {
        let mut lines = vec![
            self.name(),
            format!("Device       {}", self.device.display()),
            format!("Capacity     {}", bytes(self.size)),
            format!("Filesystem   {}", self.filesystem),
            format!("UUID         {}", self.uuid),
            format!("Access       {}", self._access()),
        ];
        let Some(mount) = self.mounts.first() else {
            lines.push("○ Unmounted".into());
            return lines;
        };
        lines.push(format!("Mount        {}", mount.display()));
        lines.extend(_usage(mount));
        lines
    }

    fn _access(&self) -> &'static str {
        if self.readonly {
            return "Read-only device";
        }
        let readonly = self
            .mounts
            .first()
            .and_then(|mount| statvfs(mount).ok())
            .is_some_and(|stats| {
                stats.flags().contains(FsFlags::ST_RDONLY)
            });
        if readonly {
            "Read-only filesystem"
        } else {
            "Read/write device"
        }
    }
}

fn _usage(mount: &Path) -> Vec<String> {
    let Ok(stats) = statvfs(mount) else {
        return Vec::new();
    };
    let fragment = stats.fragment_size();
    let size = stats.blocks().saturating_mul(fragment);
    let free = stats.blocks_free().saturating_mul(fragment);
    let available = stats.blocks_available().saturating_mul(fragment);
    vec![
        format!("Used         {}", bytes(size.saturating_sub(free))),
        format!("Available    {}", bytes(available)),
    ]
}

fn _volume_target(block: &Block) -> Target {
    Target::Volume(block.device.clone())
}
