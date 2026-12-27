mod crypto;
mod directory;
mod setup;
mod staging;
mod transfer;
mod tree;

use crate::error::{
    ChangedSnafu, Error, FileSnafu, LocationSnafu, PermissionsSnafu,
    RecipientSnafu, Result, RuleSnafu, UninitializedSnafu,
};
use crypto::{Encryption, Proof, Publication};
use directory::Directory;
use nix::unistd::geteuid;
use rustix::fs::{FlockOperation, flock};
use snafu::{OptionExt, ResultExt, ensure};
use staging::Staging;
use std::{
    env,
    ffi::{OsStr, OsString},
    fs::{File, Metadata},
    io::{self, ErrorKind},
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
    path::{Component, Path, PathBuf},
};

pub use crypto::contents_equal;
pub use transfer::{Direction, Import, ImportControl, Transfer};
pub use tree::{Search, local_list};

pub struct Vlt {
    _secrets: Directory,
    _root: PathBuf,
}

#[derive(Clone)]
pub struct Entry {
    pub path: PathBuf,
    pub name: OsString,
    pub directory: bool,
}

pub struct Snapshot {
    file: File,
    metadata: Metadata,
    path: PathBuf,
}

#[derive(Clone, Copy)]
pub struct Save<'a> {
    pub path: &'a Path,
    pub plaintext: &'a File,
    pub previous: Option<&'a Snapshot>,
}

pub struct Relocation<'a> {
    pub entry: &'a Entry,
    pub destination: &'a Path,
}

const STORAGE_DIRECTORY: &str = "vault";

const SUFFIX: &[u8] = b".gpg";

impl Vlt {
    pub fn open() -> Result<Self> {
        let path = _location()?;
        let secrets = _required(Directory::absolute(&path), &path)?;
        let vlt = Self::_attach(secrets);
        vlt._recipient()?;
        _required(vlt._directory(Path::new("")), vlt.root())?;
        Ok(vlt)
    }

    fn _attach(secrets: Directory) -> Self {
        Self {
            _root: secrets.path.join(STORAGE_DIRECTORY),
            _secrets: secrets,
        }
    }

    fn _ensure_root(&self) -> Result<()> {
        match self._directory(Path::new("")) {
            Err(Error::File { source, .. })
                if source.kind() == ErrorKind::NotFound => {}
            available => return available.map(drop),
        }
        match self._secrets.mkdir(OsStr::new(STORAGE_DIRECTORY)) {
            Err(Error::File { source, .. })
                if source.kind() == ErrorKind::AlreadyExists => {}
            other => other?,
        }
        self._directory(Path::new(""))?;
        self._secrets.sync()
    }

    pub fn root(&self) -> &Path {
        &self._root
    }

    pub fn mkdir(&self, path: &Path) -> Result<()> {
        let _lock = self._lock()?;
        let (dir, name) = self._parent(path)?;
        dir.mkdir(name)?;
        dir.sync()
    }

    pub fn relocate(
        &self,
        Relocation { entry, destination }: Relocation<'_>,
    ) -> Result<()> {
        let _lock = self._lock()?;
        let (from, original) = self._parent(&entry.path)?;
        let (to, name) = self._parent(destination)?;
        let name = if entry.directory {
            name.to_owned()
        } else {
            _sealed_name(name)
        };
        if to.path == from.path && name == original {
            return Ok(());
        }
        directory::rename(from.place(original), to.place(&name))?;
        to.sync()?;
        from.sync()
    }

    pub fn remove(&self, entries: &[Entry]) -> Result<()> {
        let _lock = self._lock()?;
        entries.iter().try_for_each(|entry| self._remove(entry))
    }

    fn _remove(&self, entry: &Entry) -> Result<()> {
        let (parent, name) = self._parent(&entry.path)?;
        parent.remove(name)?;
        parent.sync()
    }

    pub fn new_path(&self, path: &Path) -> Result<PathBuf> {
        let (parent, name) = self._parent(path)?;
        let name = _sealed_name(name);
        parent.available(&name)?;
        Ok(path.with_file_name(name))
    }

    pub fn snapshot(&self, path: &Path) -> Result<Snapshot> {
        let (parent, name) = self._parent(path)?;
        _snapshot(parent.place(name))
    }

    pub fn prepare_new(&self, save: Save<'_>) -> Result<()> {
        let (parent, name) = self._parent(save.path)?;
        parent.available(name)?;
        let stage = crypto::stage(
            &self._staging()?,
            Encryption {
                plaintext: save.plaintext,
                recipient: &self._recipient()?,
                cancel: &crypto::CANCEL,
            },
        )?;
        crypto::verify(
            &stage,
            Proof {
                plaintext: save.plaintext,
                path: &parent.path.join(name),
                cached: false,
            },
        )
    }

    pub fn publish(
        &self,
        Save {
            path,
            plaintext,
            previous,
        }: Save<'_>,
    ) -> Result<Snapshot> {
        let (parent, name) = self._parent(path)?;
        let recipient = self._recipient()?;
        let staging = self._staging()?;
        let stage = crypto::stage(
            &staging,
            Encryption {
                plaintext,
                recipient: &recipient,
                cancel: &crypto::CANCEL,
            },
        )?;
        crypto::verify(
            &stage,
            Proof {
                plaintext,
                path: &parent.path.join(name),
                cached: true,
            },
        )?;
        let stage = staging.persistable(stage)?;
        let _lock = self._lock()?;
        let (current, name) = self._parent(path)?;
        ensure!(
            parent.identity()? == current.identity()?,
            ChangedSnafu {
                path: &current.path
            }
        );
        ensure!(
            self._recipient()? == recipient,
            RuleSnafu {
                message: "the recipient in .gpg-id changed during the save",
            }
        );
        if let Some(previous) = previous {
            let live = _snapshot(current.place(name))?;
            ensure!(
                _same(&live.metadata, &previous.metadata),
                ChangedSnafu {
                    path: current.path.join(name)
                }
            );
        }
        let file = crypto::commit(
            stage,
            Publication {
                place: current.place(name),
                replace: previous.is_some(),
            },
        )?;
        _owned_snapshot(file, current.path.join(name))
    }

    fn _recipient(&self) -> Result<String> {
        let path = self._secrets.path.join(".gpg-id");
        match gpg_store::read_recipient(&self._secrets.anchor()) {
            Err(gpg_store::StoreError::NotInitialized { .. }) => {
                UninitializedSnafu { path }.fail()
            }
            result => result.context(RecipientSnafu { path }),
        }
    }

    fn _staging(&self) -> Result<Staging> {
        Staging::open(&self._directory(Path::new(""))?)
    }

    fn _directory(&self, path: &Path) -> Result<Directory> {
        let root =
            self._secrets.external(Path::new(STORAGE_DIRECTORY))?;
        root.private()?;
        if path.as_os_str().is_empty() {
            return Ok(root);
        }
        root.directory(path)
    }

    fn _parent<'a>(
        &self,
        path: &'a Path,
    ) -> Result<(Directory, &'a OsStr)> {
        let parent = path.parent().context(RuleSnafu {
            message: "select an entry inside vlt",
        })?;
        let name = path.file_name().context(RuleSnafu {
            message: "entry has no filename",
        })?;
        Ok((self._directory(parent)?, name))
    }

    pub fn duplicate(&self) -> Result<Self> {
        Ok(Self::_attach(self._secrets.duplicate()?))
    }

    fn _lock(&self) -> Result<Directory> {
        self._acquire(FlockOperation::LockExclusive)
    }

    fn _acquire(
        &self,
        operation: FlockOperation,
    ) -> Result<Directory> {
        let root = self._directory(Path::new(""))?;
        flock(&root.file, operation)
            .map_err(io::Error::from)
            .context(FileSnafu {
                operation: "lock vlt",
                path: &root.path,
            })?;
        Ok(root)
    }
}

fn _snapshot(place: directory::Place<'_>) -> Result<Snapshot> {
    let file = place.directory.regular(place.name)?;
    _owned_snapshot(file, place.directory.path.join(place.name))
}

fn _owned_snapshot(file: File, path: PathBuf) -> Result<Snapshot> {
    let metadata = file.metadata().context(FileSnafu {
        operation: "inspect",
        path: &path,
    })?;
    ensure!(
        metadata.uid() == geteuid().as_raw(),
        PermissionsSnafu {
            path: &path,
            kind: "regular file"
        }
    );
    Ok(Snapshot {
        file,
        metadata,
        path,
    })
}

fn _same(left: &Metadata, right: &Metadata) -> bool {
    left.dev() == right.dev()
        && left.ino() == right.ino()
        && left.len() == right.len()
        && left.mtime() == right.mtime()
        && left.mtime_nsec() == right.mtime_nsec()
        && left.ctime() == right.ctime()
        && left.ctime_nsec() == right.ctime_nsec()
}

fn _location() -> Result<PathBuf> {
    let data = _absolute("XDG_DATA_HOME")
        .or_else(|| {
            _absolute("HOME").map(|home| home.join(".local/share"))
        })
        .context(LocationSnafu)?;
    Ok(data.join("yx-secrets"))
}

fn _required<T>(result: Result<T>, path: &Path) -> Result<T> {
    match result {
        Err(Error::File { source, .. })
            if source.kind() == ErrorKind::NotFound =>
        {
            UninitializedSnafu { path }.fail()
        }
        result => result,
    }
}

fn _absolute(variable: &str) -> Option<PathBuf> {
    env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

pub fn named(parent: &Path, name: &OsStr) -> Result<PathBuf> {
    _name(name)?;
    Ok(parent.join(name))
}

fn _name(name: &OsStr) -> Result<()> {
    let mut parts = Path::new(name).components();
    ensure!(
        matches!(parts.next(), Some(Component::Normal(component)) if component == name)
            && parts.next().is_none(),
        RuleSnafu {
            message: "enter one filename without a slash"
        }
    );
    Ok(())
}

fn _sealed_name(name: &OsStr) -> OsString {
    let mut name = name.to_owned();
    name.push(".gpg");
    name
}

fn _stem(name: &OsStr) -> Option<&OsStr> {
    let name =
        OsStr::from_bytes(name.as_bytes().strip_suffix(SUFFIX)?);
    _name(name).ok().map(|()| name)
}
