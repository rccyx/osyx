use snafu::Snafu;
use std::{io, num::TryFromIntError, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't list directory"))]
    ListDirectory { source: io::Error },

    #[snafu(display("select a file or directory"))]
    NothingSelected,

    #[snafu(display("select files or directories to delete"))]
    NothingToDelete,

    #[snafu(display("can't inspect directory"))]
    InspectDirectory { source: io::Error },

    #[snafu(display(
        "source and destination are the same directory"
    ))]
    SameDirectory,

    #[snafu(display("can't resolve directory path"))]
    ResolveDirectory { source: io::Error },

    #[snafu(display("{} isn't a single valid filename", path.display()))]
    InvalidName { path: PathBuf },

    #[snafu(display(
        "source and destination overlap at {}",
        path.display()
    ))]
    Overlap { path: PathBuf },

    #[snafu(display("can't inspect {}", path.display()))]
    InspectEntry { path: PathBuf, source: io::Error },

    #[snafu(display("can't inspect destination {}", path.display()))]
    InspectDestination { path: PathBuf, source: io::Error },

    #[snafu(display(
        "{} is a special file or symbolic link, which isn't supported",
        path.display()
    ))]
    Unsupported { path: PathBuf },

    #[snafu(display("filesystem is mounted read-only"))]
    ReadOnly,

    #[snafu(display("can't inspect filesystem access"))]
    Statvfs { source: nix::Error },

    #[snafu(display("can't open {}", path.display()))]
    OpenEntry { path: PathBuf, source: nix::Error },

    #[snafu(display(
        "can't open directory {} without following symbolic links",
        path.display()
    ))]
    OpenDirectory { path: PathBuf, source: nix::Error },

    #[snafu(display("can't open file {}", path.display()))]
    OpenFile { path: PathBuf, source: nix::Error },

    #[snafu(display("{} isn't a regular file", path.display()))]
    NotFile { path: PathBuf },

    #[snafu(display(
        "canceled, a folder may be there with only some of its files"
    ))]
    Canceled,

    #[snafu(display(
        "deletion canceled, already removed entries can't be restored"
    ))]
    DeleteCanceled,

    #[snafu(display("can't create directory {}", path.display()))]
    CreateDirectory { path: PathBuf, source: nix::Error },

    #[snafu(display("can't flush directory"))]
    FlushDirectory { source: io::Error },

    #[snafu(display(
        "{} changed since rename was opened",
        path.display()
    ))]
    RenameChanged { path: PathBuf },

    #[snafu(display(
        "can't rename {} to {}",
        from.display(),
        to.display()
    ))]
    Rename {
        from: PathBuf,
        to: PathBuf,
        source: nix::Error,
    },

    #[snafu(display(
        "unresolved destination collision for {}",
        path.display()
    ))]
    Unresolved { path: PathBuf },

    #[snafu(display("{} changed since review", path.display()))]
    SourceChanged { path: PathBuf },

    #[snafu(display(
        "replacing directory {} isn't supported",
        path.display()
    ))]
    DirectoryReplace { path: PathBuf },

    #[snafu(display(
        "source directory {} changed during transfer",
        path.display()
    ))]
    DirectoryChanged { path: PathBuf },

    #[snafu(display(
        "can't create a temporary destination for {}",
        path.display()
    ))]
    CreateTemporary { path: PathBuf, source: nix::Error },

    #[snafu(display("can't read {}", path.display()))]
    ReadFile { path: PathBuf, source: io::Error },

    #[snafu(display("can't write {}", path.display()))]
    WriteFile { path: PathBuf, source: io::Error },

    #[snafu(display("can't flush {}", path.display()))]
    FlushFile { path: PathBuf, source: io::Error },

    #[snafu(display("invalid read length {count}"))]
    Chunk { count: usize },

    #[snafu(display("size doesn't fit in 64 bits"))]
    Length { source: TryFromIntError },

    #[snafu(display("{} changed during transfer", path.display()))]
    ChangedDuring { path: PathBuf },

    #[snafu(display(
        "destination {} changed or isn't a regular file",
        path.display()
    ))]
    DestinationChanged { path: PathBuf },

    #[snafu(display("can't publish copied file {}", path.display()))]
    Publish { path: PathBuf, source: nix::Error },

    #[snafu(display("{} has no parent directory", path.display()))]
    NoParent { path: PathBuf },

    #[snafu(display("{} has no filename", path.display()))]
    NoName { path: PathBuf },

    #[snafu(display(
        "{} changed, destination retained and originals not removed",
        path.display()
    ))]
    MoveChanged { path: PathBuf },

    #[snafu(display("{} changed identity during move", path.display()))]
    MoveIdentity { path: PathBuf },

    #[snafu(display("{} changed during move", path.display()))]
    MoveSourceChanged { path: PathBuf },

    #[snafu(display("can't remove {}", path.display()))]
    Remove { path: PathBuf, source: nix::Error },

    #[snafu(display(
        "{} changed since delete review",
        path.display()
    ))]
    ReviewChanged { path: PathBuf },

    #[snafu(display("selection changed during delete scan"))]
    ScanChanged,

    #[snafu(display(
        "{} changed during delete scan",
        path.display()
    ))]
    ScanEntryChanged { path: PathBuf },

    #[snafu(display("{} changed during deletion", path.display()))]
    DeleteChanged { path: PathBuf },
}
