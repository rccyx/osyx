use super::{
    Snapshot,
    directory::Place,
    staging::{Ciphertext, Staging},
};
use crate::error::{FileSnafu, Result, VerificationSnafu};
use gpg_store::{FileEncryption, Plaintext};
use snafu::{ResultExt, ensure};
use std::{
    fs::File,
    io::{self, ErrorKind, Read, Seek, Write},
    path::Path,
    sync::atomic::AtomicBool,
};
use tempfile::NamedTempFile;
use zeroize::Zeroizing;

pub(super) static CANCEL: AtomicBool = AtomicBool::new(false);

impl Snapshot {
    pub fn read_plaintext(
        &self,
        output: &mut (impl Write + Send),
    ) -> Result<()> {
        let source = _reader(&self.file, &self.path)?;
        Ok(gpg_store::decrypt_into(
            source,
            Plaintext {
                output,
                cancel: &CANCEL,
            },
        )?)
    }
}

pub fn contents_equal(left: &File, right: &File) -> Result<bool> {
    let path = Path::new("edit workspace");
    let mut left = _reader(left, path)?;
    let mut right = _reader(right, path)?;
    let mut expected = Zeroizing::new([0_u8; 8192]);
    let mut found = Zeroizing::new([0_u8; 8192]);
    let context = |_: &mut io::Error| FileSnafu {
        operation: "compare plaintext for",
        path,
    };
    loop {
        let count = left
            .read(expected.as_mut_slice())
            .with_context(context)?;
        let Some(chunk) = found.get_mut(..count) else {
            return Ok(false);
        };
        match right.read_exact(chunk) {
            Ok(()) => (),
            Err(error)
                if error.kind() == io::ErrorKind::UnexpectedEof =>
            {
                return Ok(false);
            }
            Err(source) => return Err(source).with_context(context),
        }
        if expected.get(..count) != Some(chunk) {
            return Ok(false);
        }
        if count == 0 {
            return Ok(right
                .read(found.as_mut_slice())
                .with_context(context)?
                == 0);
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Encryption<'a> {
    pub(super) plaintext: &'a File,
    pub(super) recipient: &'a str,
    pub(super) cancel: &'a AtomicBool,
}

pub(super) fn stage(
    staging: &Staging,
    encryption: Encryption<'_>,
) -> Result<Ciphertext> {
    let Encryption {
        plaintext,
        recipient,
        cancel,
    } = encryption;
    let path = &staging.directory.path;
    let source = _reader(plaintext, path)?;
    let ciphertext = staging.ciphertext(plaintext)?;
    let destination =
        ciphertext.file().try_clone().context(FileSnafu {
            operation: "open ciphertext stage in",
            path,
        })?;
    gpg_store::encrypt_file(
        recipient,
        FileEncryption {
            source,
            destination,
            cancel,
        },
    )?;
    Ok(ciphertext)
}

#[derive(Clone, Copy)]
pub(super) struct Proof<'a> {
    pub(super) plaintext: &'a File,
    pub(super) path: &'a Path,
    pub(super) cached: bool,
}

pub(super) fn verify(
    stage: &Ciphertext,
    proof: Proof<'_>,
) -> Result<()> {
    let Proof {
        plaintext,
        path,
        cached,
    } = proof;
    let encrypted = _reader(stage.file(), path)?;
    let mut verification = Verification {
        reader: _reader(plaintext, path)?,
        matches: true,
    };
    let output = Plaintext {
        output: &mut verification,
        cancel: &CANCEL,
    };
    if cached {
        gpg_store::decrypt_cached_into(encrypted, output)?;
    } else {
        gpg_store::decrypt_into(encrypted, output)?;
    }
    let mut last = Zeroizing::new([0]);
    let remaining = verification
        .reader
        .read(last.as_mut_slice())
        .context(FileSnafu {
            operation: "verify",
            path,
        })?;
    ensure!(
        verification.matches && remaining == 0,
        VerificationSnafu
    );
    Ok(())
}

pub(super) fn decrypt_to(
    source: File,
    destination: &mut File,
) -> Result<()> {
    Ok(gpg_store::decrypt_into(
        source,
        Plaintext {
            output: destination,
            cancel: &CANCEL,
        },
    )?)
}

#[derive(Clone, Copy)]
pub(super) struct Publication<'a> {
    pub(super) place: Place<'a>,
    pub(super) replace: bool,
}

pub(super) fn commit(
    stage: NamedTempFile,
    publication: Publication<'_>,
) -> Result<File> {
    let Publication {
        place:
            Place {
                directory: parent,
                name,
            },
        replace,
    } = publication;
    let path = parent.path.join(name);
    let context = |_: &mut io::Error| FileSnafu {
        operation: "publish",
        path: &path,
    };
    stage.as_file().sync_all().with_context(context)?;
    let destination = parent.anchor().join(name);
    let published = if replace {
        stage.persist(destination)
    } else {
        stage.persist_noclobber(destination)
    };
    let file = published
        .map_err(|error| error.error)
        .with_context(context)?;
    parent.sync()?;
    Ok(file)
}

fn _reader(file: &File, path: &Path) -> Result<File> {
    let mut reader = file.try_clone().context(FileSnafu {
        operation: "copy file handle for",
        path,
    })?;
    reader.rewind().context(FileSnafu {
        operation: "rewind",
        path,
    })?;
    Ok(reader)
}

struct Verification {
    reader: File,
    matches: bool,
}

impl Write for Verification {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let mut expected = Zeroizing::new([0_u8; 8192]);
        for chunk in data.chunks(expected.len()) {
            self._compare(Chunk {
                bytes: chunk,
                scratch: expected.as_mut_slice(),
            })?;
        }
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct Chunk<'a> {
    bytes: &'a [u8],
    scratch: &'a mut [u8],
}

impl Verification {
    fn _compare(
        &mut self,
        Chunk { bytes, scratch }: Chunk<'_>,
    ) -> io::Result<()> {
        let expected = scratch
            .get_mut(..bytes.len())
            .ok_or(ErrorKind::InvalidData)?;
        match self.reader.read_exact(expected) {
            Ok(()) => self.matches &= expected == bytes,
            Err(error)
                if error.kind() == ErrorKind::UnexpectedEof =>
            {
                self.matches = false;
            }
            Err(error) => return Err(error),
        }
        Ok(())
    }
}
