use super::{
    _sealed_name, _stem, Entry, Vlt,
    crypto::{self, Encryption, Publication},
    directory::{self, Directory, Place},
    staging::Staging,
};
use crate::error::{
    FileSnafu, ImportCancelledSnafu, Result, RuleSnafu,
};
use rustix::fs::FlockOperation;
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    ffi::{OsStr, OsString},
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::SyncSender,
    },
};
use tempfile::NamedTempFile;

#[derive(Clone, Copy)]
pub enum Direction {
    Import,
    Export,
}

pub struct Transfer {
    pub direction: Direction,
    pub sources: Vec<Entry>,
    pub destination: PathBuf,
}

#[derive(Clone, Copy)]
enum Copy<'a> {
    Encrypt {
        recipient: &'a str,
        control: &'a ImportControl,
        staging: &'a Staging,
    },
    Decrypt,
}

struct Tree<'a> {
    source: &'a Directory,
    destination: &'a Directory,
    copy: Copy<'a>,
}

pub struct Import<'a> {
    pub transfer: &'a Transfer,
    pub control: &'a ImportControl,
}

pub struct ImportControl {
    pub cancel: AtomicBool,
    pub progress: SyncSender<PathBuf>,
}

impl ImportControl {
    fn check(&self) -> Result<()> {
        ensure!(
            !self.cancel.load(Ordering::Relaxed),
            ImportCancelledSnafu
        );
        Ok(())
    }
}

impl Vlt {
    pub fn import(
        &self,
        Import { transfer, control }: Import<'_>,
    ) -> Result<()> {
        let _lock =
            self._acquire(FlockOperation::NonBlockingLockExclusive)?;
        let destination = self._directory(&transfer.destination)?;
        let recipient = self._recipient()?;
        let staging = self._staging()?;
        for entry in &transfer.sources {
            let source = self._import_parent(&entry.path)?;
            let tree = Tree {
                source: &source,
                destination: &destination,
                copy: Copy::Encrypt {
                    recipient: &recipient,
                    control,
                    staging: &staging,
                },
            };
            let name = entry.path.file_name().context(RuleSnafu {
                message: "import source has no filename",
            })?;
            tree.entry(Item {
                name,
                directory: entry.directory,
            })?;
        }
        Ok(())
    }

    fn _import_parent(&self, path: &Path) -> Result<Directory> {
        ensure!(
            !path.starts_with(self.root())
                && !self.root().starts_with(path),
            RuleSnafu {
                message: "choose an import source outside vlt"
            }
        );
        let parent = path.parent().context(RuleSnafu {
            message: "select a file or directory to import",
        })?;
        Directory::absolute(parent)
    }

    pub fn export(&self, transfer: &Transfer) -> Result<()> {
        let _lock = self._lock()?;
        let destination = Directory::absolute(&transfer.destination)?;
        ensure!(
            !destination.path.starts_with(self.root()),
            RuleSnafu {
                message: "choose an export destination outside vlt",
            }
        );
        for entry in &transfer.sources {
            let (source, name) = self._parent(&entry.path)?;
            let tree = Tree {
                source: &source,
                destination: &destination,
                copy: Copy::Decrypt,
            };
            tree.entry(Item {
                name,
                directory: entry.directory,
            })?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Item<'a> {
    name: &'a OsStr,
    directory: bool,
}

impl Tree<'_> {
    fn entry(&self, item: Item<'_>) -> Result<()> {
        self.copy.check()?;
        let target = self.copy.target(&item)?;
        self.destination.available(&target)?;
        if item.directory {
            let source = self.source.place(item.name);
            let destination = self.destination.place(&target);
            return self.copy.tree(Branch {
                source,
                destination,
            });
        }
        self.file(item.name)
    }

    fn file(&self, name: &OsStr) -> Result<()> {
        self.copy.check()?;
        let target = self.copy.filename(name)?;
        let contents = self.source.regular(name)?;
        let stage = match self.copy {
            Copy::Encrypt {
                recipient,
                control,
                staging,
            } => {
                let _progress = control
                    .progress
                    .try_send(self.source.path.join(name));
                let ciphertext = crypto::stage(
                    staging,
                    Encryption {
                        plaintext: &contents,
                        recipient,
                        cancel: &control.cancel,
                    },
                )?;
                staging.persistable(ciphertext)?
            }
            Copy::Decrypt => {
                let mut stage = NamedTempFile::with_prefix_in(
                    ".vlt-",
                    self.destination.anchor(),
                )
                .context(FileSnafu {
                    operation: "stage export in",
                    path: &self.destination.path,
                })?;
                crypto::decrypt_to(contents, stage.as_file_mut())?;
                stage
            }
        };
        self.copy.check()?;
        crypto::commit(
            stage,
            Publication {
                place: self.destination.place(&target),
                replace: false,
            },
        )?;
        Ok(())
    }

    fn children(&self) -> Result<()> {
        let context = |_: &mut std::io::Error| FileSnafu {
            operation: "read directory",
            path: &self.source.path,
        };
        for item in fs::read_dir(self.source.anchor())
            .with_context(context)?
        {
            self.child(&item.with_context(context)?)?;
        }
        self.destination.sync()
    }

    fn child(&self, item: &fs::DirEntry) -> Result<()> {
        self.copy.check()?;
        let name = item.file_name();
        let kind = item.file_type().context(FileSnafu {
            operation: "inspect",
            path: self.source.path.join(&name),
        })?;
        if kind.is_dir() {
            let source =
                self.copy.directory(self.source.place(&name))?;
            self.destination.mkdir(&name)?;
            let destination =
                self.destination.directory(Path::new(&name))?;
            return Tree {
                source: &source,
                destination: &destination,
                copy: self.copy,
            }
            .children();
        }
        match self.copy {
            Copy::Encrypt { .. } if !kind.is_file() => RuleSnafu { message: "directory contains a symlink or special file" }.fail(),
            Copy::Decrypt if !kind.is_file() || _stem(&name).is_none() => Ok(()),
            _ => self.file(&name),
        }
    }
}

#[derive(Clone, Copy)]
struct Branch<'a> {
    source: Place<'a>,
    destination: Place<'a>,
}

impl Copy<'_> {
    fn check(self) -> Result<()> {
        match self {
            Self::Encrypt { control, .. } => control.check(),
            Self::Decrypt => Ok(()),
        }
    }

    fn tree(self, branch: Branch<'_>) -> Result<()> {
        let source = self.directory(branch.source)?;
        let destination = branch.destination.directory;
        let parent = match self {
            Self::Encrypt { staging, .. } => &staging.directory,
            Self::Decrypt => destination,
        };
        let workspace = tempfile::Builder::new()
            .prefix(".vlt-")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in(parent.anchor())
            .context(FileSnafu {
                operation: "stage directory in",
                path: &parent.path,
            })?;
        let name =
            workspace.path().file_name().context(RuleSnafu {
                message: "staged directory has no name",
            })?;
        let stage = parent.directory(Path::new(name))?;
        Tree {
            source: &source,
            destination: &stage,
            copy: self,
        }
        .children()?;
        self.check()?;
        directory::rename(parent.place(name), branch.destination)?;
        destination.sync()
    }

    fn directory(self, place: Place<'_>) -> Result<Directory> {
        let path = Path::new(place.name);
        match self {
            Self::Encrypt { .. } => place.directory.external(path),
            Self::Decrypt => place.directory.directory(path),
        }
    }

    fn target(self, item: &Item<'_>) -> Result<OsString> {
        if item.directory {
            return Ok(item.name.to_owned());
        }
        self.filename(item.name)
    }

    fn filename(self, name: &OsStr) -> Result<OsString> {
        match self {
            Self::Encrypt { .. } => Ok(_sealed_name(name)),
            Self::Decrypt => Ok(_stem(name)
                .context(RuleSnafu {
                    message: "select a GPG file to export",
                })?
                .to_owned()),
        }
    }
}
