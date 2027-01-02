use self::error::{
    CreateSnafu, DecryptSnafu, EncryptSnafu, ExistsSnafu,
    InvalidEntrySnafu, ListSnafu, MissingSnafu, NamespaceSnafu,
    PublishSnafu, RemoveSnafu, TemporarySnafu, VerificationSnafu,
};
use crate::{Name, crypto};
use snafu::{ResultExt, ensure};
use std::{
    fs::{self, DirBuilder, DirEntry},
    io::{ErrorKind, Write},
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use zeroize::Zeroizing;

pub use error::Error;
pub use recipient::{
    check_recipient, initialize_recipient, read_recipient,
};

mod error;
mod private;
mod recipient;

// `.gpg-id` lives in the root, entries live in root/namespace, so
// several tools share one recipient without sharing entries
pub struct Store {
    _root: PathBuf,
    _dir: PathBuf,
}

#[derive(Clone, Copy)]
pub struct Entry<'a> {
    pub name: &'a Name,
    pub plaintext: &'a [u8],
    pub replace: bool,
}

#[derive(Clone, Copy)]
struct Sealing<'a> {
    dir: &'a Path,
    recipient: &'a str,
    destination: &'a Path,
    plaintext: &'a [u8],
}

const EXTENSION: &str = ".gpg";

impl Store {
    pub fn new(
        root: PathBuf,
        namespace: &str,
    ) -> Result<Self, Error> {
        let namespace =
            Name::parse(namespace).context(NamespaceSnafu)?;
        let dir = root.join(namespace.as_str());
        Ok(Self {
            _root: root,
            _dir: dir,
        })
    }

    pub fn initialize(
        &self,
        recipient: Option<&str>,
    ) -> Result<(), Error> {
        DirBuilder::new()
            .recursive(true)
            .mode(private::PRIVATE_DIRECTORY)
            .create(&self._root)
            .context(CreateSnafu { dir: &self._root })?;
        private::directory(&self._root)?;
        initialize_recipient(&self._root, recipient)?;
        self._create_namespace()
    }

    pub fn recipient(&self) -> Result<String, Error> {
        private::directory(&self._root)?;
        read_recipient(&self._root)
    }

    pub fn path(&self, name: &Name) -> Result<PathBuf, Error> {
        self.recipient()?;
        if !self._namespace()? {
            return MissingSnafu { name: name.clone() }.fail();
        }
        let path = self._entry(name);
        match private::file(&path) {
            Err(Error::Open { source, .. })
                if source.kind() == ErrorKind::NotFound =>
            {
                MissingSnafu { name: name.clone() }.fail()
            }
            opened => opened.map(|_| path),
        }
    }

    pub fn read(
        &self,
        name: &Name,
    ) -> Result<Zeroizing<Vec<u8>>, Error> {
        let path = self.path(name)?;
        crypto::decrypt(&path).context(DecryptSnafu { path })
    }

    pub fn read_cached(
        &self,
        name: &Name,
    ) -> Result<Zeroizing<Vec<u8>>, Error> {
        let path = self.path(name)?;
        crypto::decrypt_cached(&path).context(DecryptSnafu { path })
    }

    pub fn write(&self, entry: Entry<'_>) -> Result<(), Error> {
        let recipient = self.recipient()?;
        self._create_namespace()?;
        let destination = self._entry(entry.name);
        if entry.replace {
            self.path(entry.name)?;
        } else {
            ensure!(
                !private::exists(&destination)?,
                ExistsSnafu {
                    name: entry.name.clone()
                }
            );
        }
        let sealed = _seal(Sealing {
            dir: &self._dir,
            recipient: &recipient,
            destination: &destination,
            plaintext: entry.plaintext,
        })?;
        let published = if entry.replace {
            sealed.persist(&destination)
        } else {
            sealed.persist_noclobber(&destination)
        };
        published.context(PublishSnafu { path: &destination })?;
        private::sync(&self._dir)
    }

    pub fn list(&self) -> Result<Vec<Name>, Error> {
        self.recipient()?;
        if !self._namespace()? {
            return Ok(Vec::new());
        }
        let entries = fs::read_dir(&self._dir)
            .context(ListSnafu { dir: &self._dir })?;
        let mut names = entries
            .map(|entry| {
                _listed(
                    &entry.context(ListSnafu { dir: &self._dir })?,
                )
            })
            .filter_map(Result::transpose)
            .collect::<Result<Vec<_>, _>>()?;
        names.sort_unstable_by(|left, right| {
            left.as_str().cmp(right.as_str())
        });
        Ok(names)
    }

    pub fn remove(&self, name: &Name) -> Result<(), Error> {
        let path = self.path(name)?;
        fs::remove_file(&path).context(RemoveSnafu { path })?;
        private::sync(&self._dir)
    }

    fn _entry(&self, name: &Name) -> PathBuf {
        self._dir.join(format!("{name}{EXTENSION}"))
    }

    // a namespace nobody wrote to yet is simply empty
    fn _namespace(&self) -> Result<bool, Error> {
        if !private::exists(&self._dir)? {
            return Ok(false);
        }
        private::directory(&self._dir)?;
        Ok(true)
    }

    fn _create_namespace(&self) -> Result<(), Error> {
        if self._namespace()? {
            return Ok(());
        }
        match DirBuilder::new()
            .mode(private::PRIVATE_DIRECTORY)
            .create(&self._dir)
        {
            Err(error)
                if error.kind() == ErrorKind::AlreadyExists => {}
            created => {
                created.context(CreateSnafu { dir: &self._dir })?;
            }
        }
        private::directory(&self._dir)?;
        private::sync(&self._root)
    }
}

fn _seal(sealing: Sealing<'_>) -> Result<NamedTempFile, Error> {
    let Sealing {
        dir,
        recipient,
        destination,
        plaintext,
    } = sealing;
    let encrypted = crypto::encrypt(recipient, plaintext)
        .context(EncryptSnafu { recipient })?;
    let mut temporary =
        NamedTempFile::new_in(dir).context(TemporarySnafu { dir })?;
    temporary
        .write_all(&encrypted)
        .and_then(|()| temporary.as_file().sync_all())
        .context(TemporarySnafu { dir })?;
    let verified =
        crypto::decrypt(temporary.path()).context(DecryptSnafu {
            path: temporary.path(),
        })?;
    ensure!(
        verified.as_slice() == plaintext,
        VerificationSnafu { path: destination }
    );
    Ok(temporary)
}

fn _listed(entry: &DirEntry) -> Result<Option<Name>, Error> {
    let path = entry.path();
    let file_name = entry.file_name();
    let Some(stem) = file_name
        .to_str()
        .and_then(|name| name.strip_suffix(EXTENSION))
    else {
        return Ok(None);
    };
    let name = Name::parse(stem)
        .context(InvalidEntrySnafu { path: &path })?;
    private::file(&path)?;
    Ok(Some(name))
}
