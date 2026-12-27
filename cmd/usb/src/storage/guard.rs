use super::{
    Block, Drive, Error,
    error::{
        DependentSnafu, DeviceIdentitySnafu, DisappearedSnafu,
        HoldersSnafu, InspectSnafu, MissingSequenceSnafu,
        MountGoneSnafu, MountIdentitySnafu, MountNotDirectorySnafu,
        MountedElsewhereSnafu, MountedSnafu, MountinfoSnafu,
        OpenMountSnafu, ReadOnlySnafu, SequenceChangedSnafu,
        SwapSnafu, SwapsSnafu, SystemDriveSnafu, SystemMountSnafu,
        SystemVolumeSnafu, UnmountedSnafu, UnusableSnafu,
    },
};
use nix::sys::stat::{major, minor};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    fs::{self, File},
    os::unix::fs::{FileTypeExt, MetadataExt},
    path::{Path, PathBuf},
};

pub struct Mount {
    pub root: PathBuf,
    pub fd: File,
    _number: u64,
    _sequence: u64,
}

const SYSTEM_MOUNTS: [&str; 12] = [
    "/",
    "/boot",
    "/boot/efi",
    "/usr",
    "/var",
    "/home",
    "/etc",
    "/opt",
    "/root",
    "/srv",
    "/tmp",
    "/run",
];

pub fn sequence(number: u64) -> Option<u64> {
    let path = _sysfs(number).canonicalize().ok()?;
    fs::read_to_string(path.join("diskseq"))
        .or_else(|_| {
            fs::read_to_string(
                path.parent().unwrap_or(&path).join("diskseq"),
            )
        })
        .ok()?
        .trim()
        .parse()
        .ok()
}

pub fn device(block: &Block) -> Result<(), Error> {
    let device = &block.device;
    let meta = fs::metadata(device)
        .context(InspectSnafu { path: device })?;
    ensure!(
        meta.file_type().is_block_device()
            && meta.rdev() == block.number,
        DeviceIdentitySnafu { device }
    );
    ensure!(
        block.sequence.is_some()
            && block.sequence == sequence(block.number),
        SequenceChangedSnafu { device }
    );
    Ok(())
}

pub fn can_unmount(block: &Block) -> Result<(), Error> {
    let device = &block.device;
    ensure!(!block.system, SystemVolumeSnafu { device });
    ensure!(
        !block.mounts.iter().any(|path| _system_mount(path)),
        SystemMountSnafu { device }
    );
    Ok(())
}

pub fn idle(drive: &Drive, write: bool) -> Result<(), Error> {
    let device = &drive.block.device;
    ensure!(!drive.block.system, SystemDriveSnafu { device });
    ensure!(
        !write || !drive.block.readonly,
        ReadOnlySnafu { device }
    );
    for block in std::iter::once(&drive.block).chain(&drive.volumes) {
        _idle(block, write)?;
    }
    Ok(())
}

impl Mount {
    pub fn open(block: &Block) -> Result<Self, Error> {
        device(block)?;
        let device = &block.device;
        let root = block
            .mounts
            .first()
            .context(UnmountedSnafu { device })?
            .clone();
        let fd = File::open(&root)
            .context(OpenMountSnafu { path: &root })?;
        let meta =
            fd.metadata().context(InspectSnafu { path: &root })?;
        ensure!(
            meta.is_dir(),
            MountNotDirectorySnafu { path: &root }
        );
        let mount = Self {
            _number: block.number,
            _sequence: block
                .sequence
                .context(MissingSequenceSnafu { device })?,
            root,
            fd,
        };
        mount.check()?;
        Ok(mount)
    }

    pub fn check(&self) -> Result<(), Error> {
        let path = &self.root;
        let actual =
            fs::metadata(path).context(MountGoneSnafu { path })?;
        let pinned =
            self.fd.metadata().context(InspectSnafu { path })?;
        ensure!(
            actual.dev() == self._number
                && pinned.dev() == self._number
                && sequence(self._number) == Some(self._sequence),
            MountIdentitySnafu { path }
        );
        Ok(())
    }
}

fn _idle(block: &Block, write: bool) -> Result<(), Error> {
    device(block)?;
    let device = &block.device;
    ensure!(
        !block.system && (!write || !block.readonly),
        UnusableSnafu { device }
    );
    ensure!(block.mounts.is_empty(), MountedSnafu { device });
    let sys = _sysfs(block.number);
    ensure!(sys.exists(), DisappearedSnafu { device });
    let holders = sys.join("holders");
    let mut dependents = fs::read_dir(&holders)
        .context(HoldersSnafu { path: &holders })?;
    ensure!(dependents.next().is_none(), DependentSnafu { device });
    _unmounted(block)?;
    _unswapped(block)
}

fn _unmounted(block: &Block) -> Result<(), Error> {
    let id = _id(block.number);
    let mounts = fs::read_to_string("/proc/self/mountinfo")
        .context(MountinfoSnafu)?;
    ensure!(
        !mounts.lines().any(|line| line.split_whitespace().nth(2)
            == Some(id.as_str())),
        MountedElsewhereSnafu {
            device: &block.device
        }
    );
    Ok(())
}

fn _unswapped(block: &Block) -> Result<(), Error> {
    let swaps =
        fs::read_to_string("/proc/swaps").context(SwapsSnafu)?;
    for path in swaps
        .lines()
        .skip(1)
        .filter_map(|line| line.split_whitespace().next())
    {
        let meta =
            fs::metadata(path).context(InspectSnafu { path })?;
        ensure!(
            meta.rdev() != block.number && meta.dev() != block.number,
            SwapSnafu {
                device: &block.device
            }
        );
    }
    Ok(())
}

fn _system_mount(path: &Path) -> bool {
    SYSTEM_MOUNTS.iter().any(|mount| path == Path::new(mount))
}

fn _sysfs(number: u64) -> PathBuf {
    PathBuf::from("/sys/dev/block").join(_id(number))
}

fn _id(number: u64) -> String {
    format!("{}:{}", major(number), minor(number))
}
