use super::{
    Direction, Error, File, Plan,
    error::{
        IrregularSnafu, LinkedSourceSnafu, NoBucketSnafu,
        NonUtf8Snafu, NotPrefixSnafu, ReadSnafu, UnnamedSnafu,
    },
};
use crate::remote::Location;
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};

struct Pending {
    _local: PathBuf,
    _key: String,
}

struct Walk<'a> {
    _bucket: &'a str,
    _files: &'a mut Vec<File>,
}

pub(super) fn prepare(
    sources: Vec<PathBuf>,
    destination: &Location,
) -> Result<Plan, Error> {
    ensure!(!destination.bucket.is_empty(), NoBucketSnafu);
    ensure!(
        destination.key.is_empty() || destination.key.ends_with('/'),
        NotPrefixSnafu
    );
    let mut files = Vec::new();
    for source in sources {
        let name = source
            .file_name()
            .and_then(|name| name.to_str())
            .context(UnnamedSnafu { path: &source })?;
        let key = format!("{}{name}", destination.key);
        let start = Pending {
            _local: source,
            _key: key,
        };
        let walk = Walk {
            _bucket: &destination.bucket,
            _files: &mut files,
        };
        _walk(start, walk)?;
    }
    files.sort_by(|a, b| a.location.key.cmp(&b.location.key));
    Ok(Plan {
        direction: Direction::Upload,
        files,
    })
}

fn _walk(start: Pending, walk: Walk<'_>) -> Result<(), Error> {
    let Walk {
        _bucket: bucket,
        _files: files,
    } = walk;
    let mut pending = vec![start];
    while let Some(Pending {
        _local: local,
        _key: mut key,
    }) = pending.pop()
    {
        let metadata = fs::symlink_metadata(&local)
            .context(ReadSnafu { path: &local })?;
        ensure!(
            !metadata.is_symlink(),
            LinkedSourceSnafu { path: &local }
        );
        ensure!(
            metadata.is_dir() || metadata.is_file(),
            IrregularSnafu { path: &local }
        );
        if metadata.is_dir() {
            key.push('/');
            pending.extend(_children(&local, &key)?);
        }
        files.push(File {
            location: Location {
                bucket: bucket.into(),
                key,
            },
            bytes: if metadata.is_dir() { 0 } else { metadata.len() },
            directory: metadata.is_dir(),
            local,
            exists: false,
            etag: None,
        });
    }
    Ok(())
}

fn _children(
    directory: &Path,
    key: &str,
) -> Result<Vec<Pending>, Error> {
    let mut children = Vec::new();
    let entries = fs::read_dir(directory)
        .context(ReadSnafu { path: directory })?;
    for entry in entries {
        let entry = entry.context(ReadSnafu { path: directory })?;
        let name =
            entry.file_name().into_string().ok().with_context(
                || NonUtf8Snafu { path: entry.path() },
            )?;
        children.push(Pending {
            _local: entry.path(),
            _key: format!("{key}{name}"),
        });
    }
    Ok(children)
}
