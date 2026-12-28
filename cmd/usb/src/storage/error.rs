use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't connect to the system D-Bus"))]
    Connect { source: zbus::Error },

    #[snafu(display("can't open the UDisks2 proxy for {object}"))]
    Proxy { object: String, source: zbus::Error },

    #[snafu(display(
        "UDisks2 unavailable, install and start udisks2"
    ))]
    Objects { source: zbus::Error },

    #[snafu(display("{object} has no block properties"))]
    MissingBlock { object: String },

    #[snafu(display("{object} is missing the {name} property"))]
    MissingProperty { object: String, name: &'static str },

    #[snafu(display("invalid block device path {}", device.display()))]
    InvalidDevice { device: PathBuf },

    #[snafu(display("{} isn't a detected USB drive", path.display()))]
    NotDrive { path: PathBuf },

    #[snafu(display("{} isn't a detected USB volume", path.display()))]
    NotVolume { path: PathBuf },

    #[snafu(display(
        "{} changed identity or can't be verified",
        device.display()
    ))]
    Identity { device: PathBuf },

    #[snafu(display("mount {} first", device.display()))]
    Unmounted { device: PathBuf },

    #[snafu(display("can't open mount {}", path.display()))]
    OpenMount { path: PathBuf, source: io::Error },

    #[snafu(display("{} isn't a directory", path.display()))]
    MountNotDirectory { path: PathBuf },

    #[snafu(display("{} has no disk sequence number", device.display()))]
    MissingSequence { device: PathBuf },

    #[snafu(display("USB mount {} disappeared", path.display()))]
    MountGone { path: PathBuf, source: io::Error },

    #[snafu(display("USB mount {} changed identity", path.display()))]
    MountIdentity { path: PathBuf },

    #[snafu(display("can't inspect {}", path.display()))]
    Inspect { path: PathBuf, source: io::Error },

    #[snafu(display("{} changed identity", device.display()))]
    DeviceIdentity { device: PathBuf },

    #[snafu(display(
        "disk sequence of {} changed or is unavailable",
        device.display()
    ))]
    SequenceChanged { device: PathBuf },

    #[snafu(display(
        "refusing to unmount system volume {}",
        device.display()
    ))]
    SystemVolume { device: PathBuf },

    #[snafu(display(
        "refusing to unmount a system filesystem on {}",
        device.display()
    ))]
    SystemMount { device: PathBuf },

    #[snafu(display("refusing system drive {}", device.display()))]
    SystemDrive { device: PathBuf },

    #[snafu(display("{} is read-only", device.display()))]
    ReadOnly { device: PathBuf },

    #[snafu(display(
        "{} is a system or read-only block device",
        device.display()
    ))]
    Unusable { device: PathBuf },

    #[snafu(display(
        "unmount {} before this operation",
        device.display()
    ))]
    Mounted { device: PathBuf },

    #[snafu(display("{} disappeared", device.display()))]
    Disappeared { device: PathBuf },

    #[snafu(display("can't read block holders in {}", path.display()))]
    Holders { path: PathBuf, source: io::Error },

    #[snafu(display(
        "{} has active block dependencies",
        device.display()
    ))]
    Dependent { device: PathBuf },

    #[snafu(display("can't inspect mounted filesystems"))]
    Mountinfo { source: io::Error },

    #[snafu(display("{} is mounted", device.display()))]
    MountedElsewhere { device: PathBuf },

    #[snafu(display("can't inspect active swap"))]
    Swaps { source: io::Error },

    #[snafu(display("{} is used for swap", device.display()))]
    Swap { device: PathBuf },

    #[snafu(display(
        "{} has no mountable filesystem",
        device.display()
    ))]
    NotMountable { device: PathBuf },

    #[snafu(display("{} is already mounted", device.display()))]
    AlreadyMounted { device: PathBuf },

    #[snafu(display("can't mount {}", device.display()))]
    Mount {
        device: PathBuf,
        source: zbus::Error,
    },

    #[snafu(display("{} isn't mounted", device.display()))]
    NotMounted { device: PathBuf },

    #[snafu(display("can't unmount {}", device.display()))]
    Unmount {
        device: PathBuf,
        source: zbus::Error,
    },

    #[snafu(display(
        "powering off {} may affect another drive in its enclosure",
        device.display()
    ))]
    SharedEnclosure { device: PathBuf },

    #[snafu(display(
        "a volume on {} is still mounted",
        device.display()
    ))]
    StillMounted { device: PathBuf },

    #[snafu(display("can't power off {}", device.display()))]
    PowerOff {
        device: PathBuf,
        source: zbus::Error,
    },

    #[snafu(display("can't run pkcheck to ask for your password"))]
    Ask { source: io::Error },

    #[snafu(display(
        "nothing changed, writing to a drive needs your password"
    ))]
    Refused,

    #[snafu(display("can't open {} exclusively", device.display()))]
    OpenDevice {
        device: PathBuf,
        source: zbus::Error,
    },

    #[snafu(display(
        "can't inspect the descriptor for {}",
        device.display()
    ))]
    InspectDescriptor { device: PathBuf, source: io::Error },

    #[snafu(display(
        "authorized descriptor doesn't match {}",
        device.display()
    ))]
    DescriptorMismatch { device: PathBuf },

    #[snafu(display(
        "{} isn't a filesystem partition",
        device.display()
    ))]
    NotPartition { device: PathBuf },

    #[snafu(display(
        "parent drive of {} disappeared",
        device.display()
    ))]
    ParentGone { device: PathBuf },

    #[snafu(display("can't format {}", device.display()))]
    Format {
        device: PathBuf,
        source: zbus::Error,
    },

    #[snafu(display(
        "can't replace the partition table on {}",
        device.display()
    ))]
    Table {
        device: PathBuf,
        source: zbus::Error,
    },

    #[snafu(display(
        "can't create and format a partition on {}",
        device.display()
    ))]
    Partition {
        device: PathBuf,
        source: zbus::Error,
    },

    #[snafu(display(
        "UDisks2 returned no partition for {}",
        device.display()
    ))]
    NoPartition { device: PathBuf },
}
