use crate::gpg;
use snafu::Snafu;
use std::{io, path::PathBuf, str::Utf8Error};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Gpg { source: gpg::Error },

    #[snafu(display("can't resolve {}", path.display()))]
    Resolve { path: PathBuf, source: io::Error },

    #[snafu(display("can't inspect {}", path.display()))]
    Inspect { path: PathBuf, source: io::Error },

    #[snafu(display("not a regular file or directory: {}", path.display()))]
    Kind { path: PathBuf },

    #[snafu(display("{} has no file name", path.display()))]
    Name { path: PathBuf },

    #[snafu(display("duplicate output: {}", path.display()))]
    Duplicate { path: PathBuf },

    #[snafu(display(
        "selection includes a directory and one of its descendants: {}",
        path.display()
    ))]
    Nested { path: PathBuf },

    #[snafu(display(
        "encrypted file must end in .gpg or .asc: {}",
        path.display()
    ))]
    Suffix { path: PathBuf },

    #[snafu(display("destination already exists: {}", path.display()))]
    Exists { path: PathBuf },

    #[snafu(display("can't open {}", path.display()))]
    Open { path: PathBuf, source: io::Error },

    #[snafu(display("not a regular file: {}", path.display()))]
    Irregular { path: PathBuf },

    #[snafu(display("can't stage output next to {}", path.display()))]
    Stage { path: PathBuf, source: io::Error },

    #[snafu(display("GnuPG wrote nothing for {}", path.display()))]
    Empty { path: PathBuf },

    #[snafu(display("can't publish {}", path.display()))]
    Publish { path: PathBuf, source: io::Error },

    #[snafu(display("can't move {} to {}", from.display(), to.display()))]
    Rename {
        from: PathBuf,
        to: PathBuf,
        source: nix::Error,
    },

    #[snafu(display("can't sync {}", path.display()))]
    Sync { path: PathBuf, source: io::Error },

    #[snafu(display("can't read source metadata for {}", path.display()))]
    Metadata {
        path: PathBuf,
        source: rustix::io::Errno,
    },

    #[snafu(display(
        "filesystem didn't provide complete metadata for {}",
        path.display()
    ))]
    Incomplete { path: PathBuf },

    #[snafu(display("source is a mount point: {}", path.display()))]
    Mount { path: PathBuf },

    #[snafu(display("source contains a mount point: {}", path.display()))]
    Contained { path: PathBuf },

    #[snafu(display("can't walk {}", path.display()))]
    Walk {
        path: PathBuf,
        source: file_tree::Error,
    },

    #[snafu(display("walk returned {} outside the source", path.display()))]
    Outside { path: PathBuf },

    #[snafu(display("source changed before opening: {}", path.display()))]
    Opened { path: PathBuf },

    #[snafu(display("source changed during processing: {}", path.display()))]
    Changed { path: PathBuf },

    #[snafu(display("source changed before removal: {}", path.display()))]
    Moved { path: PathBuf },

    #[snafu(display(
        "source has hard links outside the selection: {}",
        path.display()
    ))]
    Links { path: PathBuf },

    #[snafu(display(
        "{} was written, but source {} couldn't be removed",
        output.display(),
        path.display()
    ))]
    Remove {
        output: PathBuf,
        path: PathBuf,
        source: Box<Self>,
    },

    #[snafu(display(
        "source retained at {} because restoring it failed: {restore}",
        parked.display()
    ))]
    Retained {
        parked: PathBuf,
        restore: Box<Self>,
        source: Box<Self>,
    },

    #[snafu(display("source cleanup incomplete at {}", path.display()))]
    Cleanup { path: PathBuf, source: io::Error },

    #[snafu(display("archive source changed: {}", path.display()))]
    Shifted { path: PathBuf },

    #[snafu(display("unsupported file type: {}", path.display()))]
    Unsupported { path: PathBuf },

    #[snafu(display("can't archive {}", path.display()))]
    Pack { path: PathBuf, source: io::Error },

    #[snafu(display("can't read the directory archive"))]
    Archive { source: io::Error },

    #[snafu(display("invalid archive path: {}", path.display()))]
    Path { path: PathBuf },

    #[snafu(display("unsupported archive entry: {}", path.display()))]
    Entry { path: PathBuf },

    #[snafu(display("hard link {} has no target", path.display()))]
    Unlinked { path: PathBuf },

    #[snafu(display("invalid hard link target: {}", path.display()))]
    Target { path: PathBuf },

    #[snafu(display("duplicate archive entry: {}", path.display()))]
    Repeated { path: PathBuf },

    #[snafu(display("directory archive root missing"))]
    Root,

    #[snafu(display(
        "archive entry has an invalid parent: {}",
        path.display()
    ))]
    Parent { path: PathBuf },

    #[snafu(display("can't read the decrypted preview"))]
    Preview { source: io::Error },

    #[snafu(display("preview limit is {} KiB", limit / 1024))]
    Oversized { limit: u64 },

    #[snafu(display("preview supports UTF-8 text"))]
    Binary { source: Utf8Error },

    #[snafu(display("the preview worker panicked"))]
    Worker,
}
