use crate::error::{
    CollisionSnafu, FileSnafu, PermissionsSnafu, Result, RuleSnafu,
};
use nix::unistd::geteuid;
use rustix::fs::{
    Mode, OFlags, RenameFlags, ResolveFlags, openat2, renameat_with,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    ffi::OsStr,
    fs::{self, DirBuilder, File},
    io::{self, ErrorKind},
    os::{
        fd::AsRawFd,
        unix::fs::{DirBuilderExt, MetadataExt},
    },
    path::{Component, Path, PathBuf},
};

pub(super) struct Directory {
    pub(super) file: File,
    pub(super) path: PathBuf,
}

#[derive(Clone, Copy)]
pub(super) struct Place<'a> {
    pub(super) directory: &'a Directory,
    pub(super) name: &'a OsStr,
}

#[derive(Clone, Copy)]
struct Open<'a> {
    path: &'a Path,
    flags: OFlags,
    across_mounts: bool,
}

pub(super) fn rename(from: Place<'_>, to: Place<'_>) -> Result<()> {
    renameat_with(
        &from.directory.file,
        from.name,
        &to.directory.file,
        to.name,
        RenameFlags::NOREPLACE,
    )
    .map_err(io::Error::from)
    .context(FileSnafu {
        operation: "move to",
        path: to.directory.path.join(to.name),
    })
}

impl Directory {
    pub(super) fn absolute(path: &Path) -> Result<Self> {
        let root = Self {
            file: File::open("/").context(FileSnafu {
                operation: "open",
                path: "/",
            })?,
            path: "/".into(),
        };
        let relative =
            path.strip_prefix("/").ok().context(RuleSnafu {
                message: "expected an absolute directory",
            })?;
        root.external(relative)
    }

    pub(super) fn create_absolute(path: &Path) -> Result<Self> {
        if let Some(directory) = Self::_existing(path)? {
            return Ok(directory);
        }
        let name = path.file_name().context(RuleSnafu {
            message: "expected a directory name",
        })?;
        let parent = path.parent().context(RuleSnafu {
            message: "expected an absolute directory",
        })?;
        Self::create_absolute(parent)?._create_child(name)
    }

    fn _existing(path: &Path) -> Result<Option<Self>> {
        match Self::absolute(path) {
            Err(crate::error::Error::File { source, .. })
                if source.kind() == ErrorKind::NotFound =>
            {
                Ok(None)
            }
            result => result.map(Some),
        }
    }

    fn _create_child(&self, name: &OsStr) -> Result<Self> {
        match self.mkdir(name) {
            Err(crate::error::Error::File { source, .. })
                if source.kind() == ErrorKind::AlreadyExists => {}
            result => result?,
        }
        self.sync()?;
        self.external(Path::new(name))
    }

    pub(super) fn directory(&self, path: &Path) -> Result<Self> {
        self._directory(Open {
            path,
            flags: OFlags::RDONLY | OFlags::DIRECTORY,
            across_mounts: false,
        })
    }

    pub(super) fn external(&self, path: &Path) -> Result<Self> {
        self._directory(Open {
            path,
            flags: OFlags::RDONLY | OFlags::DIRECTORY,
            across_mounts: true,
        })
    }

    fn _directory(&self, open: Open<'_>) -> Result<Self> {
        let path = self.path.join(open.path);
        Ok(Self {
            file: self._open(open)?,
            path,
        })
    }

    pub(super) fn regular(&self, name: &OsStr) -> Result<File> {
        let handle = self._open(Open {
            path: Path::new(name),
            flags: OFlags::PATH,
            across_mounts: false,
        })?;
        let path = self.path.join(name);
        let metadata = handle.metadata().context(FileSnafu {
            operation: "inspect",
            path: &path,
        })?;
        ensure!(
            metadata.is_file(),
            RuleSnafu {
                message: "expected a regular file"
            }
        );
        File::open(format!("/proc/self/fd/{}", handle.as_raw_fd()))
            .context(FileSnafu {
                operation: "read",
                path,
            })
    }

    pub(super) fn remove(&self, name: &OsStr) -> Result<()> {
        let path = self.anchor().join(name);
        let info =
            fs::symlink_metadata(&path).context(FileSnafu {
                operation: "inspect for deletion",
                path: self.path.join(name),
            })?;
        if info.is_dir() {
            self.directory(Path::new(name))?._clear()?;
            return fs::remove_dir(path).context(FileSnafu {
                operation: "remove directory",
                path: self.path.join(name),
            });
        }
        fs::remove_file(path).context(FileSnafu {
            operation: "remove file",
            path: self.path.join(name),
        })
    }

    fn _clear(&self) -> Result<()> {
        let context = |_: &mut io::Error| FileSnafu {
            operation: "read directory for deletion",
            path: &self.path,
        };
        for entry in
            fs::read_dir(self.anchor()).with_context(context)?
        {
            self.remove(&entry.with_context(context)?.file_name())?;
        }
        self.sync()
    }

    pub(super) fn private(&self) -> Result<()> {
        let metadata = self.file.metadata().context(FileSnafu {
            operation: "inspect",
            path: &self.path,
        })?;
        ensure!(
            metadata.uid() == geteuid().as_raw()
                && metadata.mode() & 0o777 == 0o700,
            PermissionsSnafu {
                path: &self.path,
                kind: "0700 directory"
            }
        );
        Ok(())
    }

    pub(super) fn anchor(&self) -> PathBuf {
        PathBuf::from(format!(
            "/proc/self/fd/{}",
            self.file.as_raw_fd()
        ))
    }

    pub(super) fn mkdir(&self, name: &OsStr) -> Result<()> {
        DirBuilder::new()
            .mode(0o700)
            .create(self.anchor().join(name))
            .context(FileSnafu {
                operation: "create directory",
                path: self.path.join(name),
            })
    }

    pub(super) fn available(&self, name: &OsStr) -> Result<()> {
        match fs::symlink_metadata(self.anchor().join(name)) {
            Ok(_) => CollisionSnafu {
                path: self.path.join(name),
            }
            .fail(),
            Err(error) if error.kind() == ErrorKind::NotFound => {
                Ok(())
            }
            Err(source) => Err(source).context(FileSnafu {
                operation: "inspect destination",
                path: self.path.join(name),
            }),
        }
    }

    pub(super) const fn place<'a>(
        &'a self,
        name: &'a OsStr,
    ) -> Place<'a> {
        Place {
            directory: self,
            name,
        }
    }

    pub(super) fn duplicate(&self) -> Result<Self> {
        let file = self.file.try_clone().context(FileSnafu {
            operation: "duplicate",
            path: &self.path,
        })?;
        Ok(Self {
            file,
            path: self.path.clone(),
        })
    }

    pub(super) fn identity(&self) -> Result<(u64, u64)> {
        self.file
            .metadata()
            .map(|meta| (meta.dev(), meta.ino()))
            .context(FileSnafu {
                operation: "inspect",
                path: &self.path,
            })
    }

    pub(super) fn sync(&self) -> Result<()> {
        self.file.sync_all().context(FileSnafu {
            operation: "sync directory",
            path: &self.path,
        })
    }

    fn _open(&self, open: Open<'_>) -> Result<File> {
        let Open {
            path,
            flags,
            across_mounts,
        } = open;
        let mut resolve =
            ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS;
        if !across_mounts {
            resolve |= ResolveFlags::NO_XDEV;
        }
        ensure!(
            path.components()
                .all(|part| matches!(part, Component::Normal(_))),
            RuleSnafu {
                message: "paths must stay inside the selected root"
            }
        );
        let target = if path.as_os_str().is_empty() {
            Path::new(".")
        } else {
            path
        };
        openat2(
            &self.file,
            target,
            flags | OFlags::CLOEXEC,
            Mode::empty(),
            resolve,
        )
        .map(File::from)
        .map_err(io::Error::from)
        .context(FileSnafu {
            operation: "open",
            path: self.path.join(path),
        })
    }
}
