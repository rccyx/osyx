use super::{
    Error, archive,
    error::{BinarySnafu, OversizedSnafu, PreviewSnafu, WorkerSnafu},
    stage,
};
use crate::gpg::{self, Gpg};
use snafu::{ResultExt, ensure};
use std::{
    io::{self, Read},
    path::Path,
    thread,
};
use zeroize::Zeroizing;

pub enum Preview {
    Text(Zeroizing<String>),
    Contents(String),
}

struct Plain {
    _bytes: Zeroizing<Vec<u8>>,
    _directory: bool,
}

const PREVIEW: u64 = 8 * 1024 * 1024;

const TEXT: u64 = 64 * 1024;

pub fn view(gpg: &Gpg<'_>, path: &Path) -> Result<Preview, Error> {
    let plain = _bounded(gpg, path)?;
    if plain._directory {
        return archive::names(plain._bytes.as_slice())
            .map(Preview::Contents);
    }
    _text(&plain._bytes)
}

// reads one byte past the limit, so an oversized payload is caught
// without buffering all of it
fn _bounded(gpg: &Gpg<'_>, path: &Path) -> Result<Plain, Error> {
    let input = stage::open(path)?;
    let (reader, writer) = io::pipe().context(PreviewSnafu)?;
    let mut bytes = Zeroizing::new(Vec::new());
    let directory = thread::scope(|scope| {
        let task = scope.spawn(|| {
            gpg::decrypt(
                gpg,
                gpg::Decryption {
                    source: input,
                    output: writer.into(),
                },
            )
        });
        let read = reader
            .take(PREVIEW.saturating_add(1))
            .read_to_end(&mut bytes)
            .context(PreviewSnafu);
        let decrypted =
            task.join().map_err(|_| WorkerSnafu.build())?;
        read?;
        let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        ensure!(size <= PREVIEW, OversizedSnafu { limit: PREVIEW });
        Ok::<_, Error>(decrypted?)
    })?;
    Ok(Plain {
        _bytes: bytes,
        _directory: directory,
    })
}

// control characters could drive the terminal, tabs and newlines stay
fn _text(bytes: &[u8]) -> Result<Preview, Error> {
    let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    ensure!(size <= TEXT, OversizedSnafu { limit: TEXT });
    let text = std::str::from_utf8(bytes).context(BinarySnafu)?;
    let clean = text
        .chars()
        .map(|ch| {
            if ch.is_control() && !matches!(ch, '\n' | '\t') {
                '�'
            } else {
                ch
            }
        })
        .collect();
    Ok(Preview::Text(Zeroizing::new(clean)))
}
