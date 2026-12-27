use super::{
    Direction, Error, File, Plan,
    error::{
        InspectSnafu, InvalidKeySnafu, LookupSnafu, OutsideSnafu,
        RootSnafu, SizeSnafu, SymlinkSnafu, TraversalSnafu,
        UnsafeKeySnafu, UnsizedSnafu, UntaggedSnafu,
    },
};
use crate::remote::{Location, Remote};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};

#[cfg(test)]
#[path = "../../../tests/unit/paths.rs"]
mod tests;

pub struct Sources {
    pub sources: Vec<Location>,
    pub root: PathBuf,
}

struct Source<'a> {
    _location: Location,
    _root: &'a Path,
    _base: String,
}

pub fn destination(
    root: &Path,
    relative: &str,
) -> Result<PathBuf, Error> {
    ensure!(
        !relative.is_empty() && !relative.starts_with('/'),
        InvalidKeySnafu { key: relative }
    );
    ensure!(
        relative
            .split('/')
            .all(|part| !matches!(part, "" | "." | "..")),
        UnsafeKeySnafu { key: relative }
    );
    let path = root.join(relative);
    validate_destination(&path)?;
    Ok(path)
}

// a symlinked directory anywhere on the way would let an object key write
// outside the download root
pub fn validate_destination(path: &Path) -> Result<(), Error> {
    let mut parent = PathBuf::new();
    for component in path.components() {
        ensure!(
            !matches!(component, Component::ParentDir),
            TraversalSnafu { path }
        );
        parent.push(component);
        match fs::symlink_metadata(&parent) {
            Ok(metadata) => ensure!(
                !metadata.is_symlink(),
                SymlinkSnafu { path: &parent }
            ),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
            }
            Err(error) => {
                return Err(error)
                    .context(InspectSnafu { path: &parent });
            }
        }
    }
    Ok(())
}

pub(super) async fn prepare(
    remote: &Remote,
    sources: Sources,
) -> Result<Plan, Error> {
    let Sources { sources, root } = sources;
    fs::create_dir_all(&root).context(RootSnafu { path: &root })?;
    let root =
        root.canonicalize().context(RootSnafu { path: &root })?;
    let mut files = Vec::new();
    for location in sources {
        let base = _base(&location);
        // a whole bucket gets its own directory, even when it's empty
        if location.key.is_empty() {
            files.push(File {
                location: location.clone(),
                local: destination(&root, &base)?,
                bytes: 0,
                directory: true,
                exists: false,
                etag: None,
            });
        }
        let prefix =
            location.key.is_empty() || location.key.ends_with('/');
        let source = Source {
            _location: location,
            _root: &root,
            _base: base,
        };
        if prefix {
            files.extend(_prefix(remote, source).await?);
        } else {
            files.push(_object(remote, source).await?);
        }
    }
    Ok(Plan {
        direction: Direction::Download,
        files,
    })
}

async fn _object(
    remote: &Remote,
    source: Source<'_>,
) -> Result<File, Error> {
    let Source {
        _location: location,
        _root: root,
        _base: base,
    } = source;
    let uri = location.uri();
    let head = remote
        .bucket(&location.bucket)
        .await?
        .head_object()
        .bucket(&location.bucket)
        .key(&location.key)
        .send()
        .await
        .context(LookupSnafu { uri: &uri })?;
    let length =
        head.content_length().context(UnsizedSnafu { uri: &uri })?;
    let etag = head.e_tag().context(UntaggedSnafu { uri: &uri })?;
    Ok(File {
        local: destination(root, &base)?,
        bytes: u64::try_from(length)
            .context(SizeSnafu { uri: &uri })?,
        etag: Some(etag.into()),
        location,
        directory: false,
        exists: false,
    })
}

async fn _prefix(
    remote: &Remote,
    source: Source<'_>,
) -> Result<Vec<File>, Error> {
    let Source {
        _location: location,
        _root: root,
        _base: base,
    } = source;
    let mut files = Vec::new();
    for object in remote.objects(&location).await? {
        let relative = object
            .key
            .strip_prefix(&location.key)
            .context(OutsideSnafu { key: &object.key })?;
        let relative =
            format!("{base}/{}", relative.trim_end_matches('/'));
        files.push(File {
            local: destination(root, relative.trim_end_matches('/'))?,
            location: Location {
                bucket: location.bucket.clone(),
                key: object.key,
            },
            bytes: object.size,
            directory: object.directory,
            exists: false,
            etag: object.etag,
        });
    }
    Ok(files)
}

fn _base(location: &Location) -> String {
    location
        .key
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or(&location.bucket)
        .to_owned()
}
