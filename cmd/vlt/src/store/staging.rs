use super::{_absolute, directory::Directory};
use crate::error::{FileSnafu, LocationSnafu, Result, RuleSnafu};
use rustix::fs::{MemfdFlags, memfd_create};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    fs::File,
    io::{self, Seek},
    path::PathBuf,
};
use tempfile::NamedTempFile;

// secrets-sync watches the store, so nothing unfinished goes there
const MEMORY_LIMIT: u64 = 256 * 1024 * 1024;

pub(super) struct Staging {
    pub(super) directory: Directory,
}

pub(super) enum Ciphertext {
    Memory(File),
    Disk(NamedTempFile),
}

impl Ciphertext {
    pub(super) fn file(&self) -> &File {
        match self {
            Self::Memory(file) => file,
            Self::Disk(stage) => stage.as_file(),
        }
    }
}

impl Staging {
    pub(super) fn open(store: &Directory) -> Result<Self> {
        let state = _absolute("XDG_STATE_HOME")
            .or_else(|| {
                _absolute("HOME")
                    .map(|home| home.join(".local/state"))
            })
            .context(LocationSnafu)?;
        let directory =
            Directory::create_absolute(&state.join("vlt/stage"))?;
        directory.private()?;
        ensure!(
            directory.identity()?.0 == store.identity()?.0,
            RuleSnafu {
                message: "vlt's staging directory must be on the same filesystem as yx-secrets",
            }
        );
        Ok(Self { directory })
    }

    pub(super) fn ciphertext(
        &self,
        plaintext: &File,
    ) -> Result<Ciphertext> {
        let size = plaintext.metadata().context(FileSnafu {
            operation: "inspect plaintext for",
            path: &self.directory.path,
        })?;
        if size.len() > MEMORY_LIMIT {
            return self._disk().map(Ciphertext::Disk);
        }
        memfd_create("vlt-ciphertext", MemfdFlags::CLOEXEC)
            .map(|fd| Ciphertext::Memory(File::from(fd)))
            .map_err(io::Error::from)
            .context(FileSnafu {
                operation: "allocate ciphertext memory",
                path: PathBuf::from("/proc/self/fd"),
            })
    }

    pub(super) fn persistable(
        &self,
        ciphertext: Ciphertext,
    ) -> Result<NamedTempFile> {
        let memory = match ciphertext {
            Ciphertext::Disk(stage) => return Ok(stage),
            Ciphertext::Memory(memory) => memory,
        };
        let mut stage = self._disk()?;
        let context = |_: &mut io::Error| FileSnafu {
            operation: "copy ciphertext into",
            path: &self.directory.path,
        };
        let mut reader = memory.try_clone().with_context(context)?;
        reader.rewind().with_context(context)?;
        io::copy(&mut reader, stage.as_file_mut())
            .with_context(context)?;
        Ok(stage)
    }

    fn _disk(&self) -> Result<NamedTempFile> {
        NamedTempFile::with_prefix_in("vlt-", self.directory.anchor())
            .context(FileSnafu {
                operation: "stage ciphertext in",
                path: &self.directory.path,
            })
    }
}
