use crate::storage;
use snafu::Snafu;
use std::{io, num::TryFromIntError, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Storage { source: storage::Error },

    #[snafu(display("can't open {}", path.display()))]
    OpenImage { path: PathBuf, source: io::Error },

    #[snafu(display("can't inspect {}", path.display()))]
    InspectImage { path: PathBuf, source: io::Error },

    #[snafu(display(
        "{} isn't a nonempty raw disk image",
        path.display()
    ))]
    EmptyImage { path: PathBuf },

    #[snafu(display(
        "{} doesn't fit on the target drive",
        path.display()
    ))]
    TooLarge { path: PathBuf },

    #[snafu(display("{} is stored on the target drive", path.display()))]
    SameDrive { path: PathBuf },

    #[snafu(display("can't flush the flashed image"))]
    FlushDevice { source: io::Error },

    #[snafu(display("can't rewind for verification"))]
    Rewind { source: io::Error },

    #[snafu(display("backup output {} already exists", path.display()))]
    Exists { path: PathBuf },

    #[snafu(display("can't inspect free space in {}", path.display()))]
    Capacity { path: PathBuf, source: nix::Error },

    #[snafu(display(
        "{} has insufficient space for a full drive backup",
        path.display()
    ))]
    Space { path: PathBuf },

    #[snafu(display("backup output {} needs a filename", path.display()))]
    NoFilename { path: PathBuf },

    #[snafu(display("can't create {}", path.display()))]
    CreatePartial { path: PathBuf, source: io::Error },

    #[snafu(display(
        "incomplete backup retained at {}",
        path.display()
    ))]
    Incomplete {
        path: PathBuf,
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },

    #[snafu(display("can't flush backup {}", path.display()))]
    FlushBackup { path: PathBuf, source: io::Error },

    #[snafu(display(
        "can't publish {} without replacing an existing file",
        path.display()
    ))]
    Publish { path: PathBuf, source: nix::Error },

    #[snafu(display(
        "operation canceled, target may contain partial data"
    ))]
    Canceled,

    #[snafu(display("verification canceled"))]
    VerifyCanceled,

    #[snafu(display("can't read image bytes"))]
    Read { source: io::Error },

    #[snafu(display("can't write image bytes"))]
    Write { source: io::Error },

    #[snafu(display("can't read the source for verification"))]
    ReadSource { source: io::Error },

    #[snafu(display("can't read the target for verification"))]
    ReadTarget { source: io::Error },

    #[snafu(display(
        "verification mismatch in chunk at byte {offset}"
    ))]
    Mismatch { offset: u64 },

    #[snafu(display("invalid image chunk of {count} bytes"))]
    Chunk { count: usize },

    #[snafu(display("image size doesn't fit in memory"))]
    Length { source: TryFromIntError },
}
