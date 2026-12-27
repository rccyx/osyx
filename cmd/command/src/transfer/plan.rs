use super::{
    Operation,
    error::{
        CollisionSnafu, DestinationSnafu, EmptySnafu, Error,
        OverlapSnafu, ReadSnafu, RemoveSnafu, RootSnafu,
        UnnamedSnafu,
    },
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Choice {
    Create,
    Pending,
    Skip,
    Replace,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub source: PathBuf,
    pub destination: Option<PathBuf>,
    pub choice: Choice,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub operation: Operation,
    pub entries: Vec<Entry>,
}

pub struct Request {
    pub operation: Operation,
    pub sources: Vec<PathBuf>,
    pub destination: Option<PathBuf>,
}

pub(super) fn remove(path: &Path) -> Result<(), Error> {
    let metadata =
        fs::symlink_metadata(path).context(ReadSnafu { path })?;
    let removed = if metadata.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    removed.context(RemoveSnafu { path })
}

impl Plan {
    /// Resolves every source and destination up front, so applying
    /// the plan never meets a path it didn't check.
    ///
    /// # Errors
    ///
    /// Fails when a source can't be read, nothing is selected, the
    /// destination is missing, or two paths overlap or collide.
    pub fn prepare(request: Request) -> Result<Self, Error> {
        let sources = _outermost(&_sources(request.sources)?);
        ensure!(!sources.is_empty(), EmptySnafu);
        let destination = request
            .destination
            .map(|path| {
                path.canonicalize().context(ReadSnafu { path })
            })
            .transpose()?;
        if request.operation != Operation::Remove {
            let directory = destination
                .as_ref()
                .is_some_and(|path| path.is_dir());
            ensure!(directory, DestinationSnafu);
        }
        let mut targets = BTreeSet::new();
        let entries = sources
            .into_iter()
            .map(|source| {
                let name = source.file_name().unwrap_or_default();
                let destination =
                    destination.as_ref().map(|root| root.join(name));
                _entry(
                    &mut targets,
                    Entry {
                        source,
                        destination,
                        choice: Choice::Create,
                    },
                )
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            operation: request.operation,
            entries,
        })
    }

    #[must_use]
    pub fn resolved(&self) -> bool {
        self.entries
            .iter()
            .all(|entry| entry.choice != Choice::Pending)
    }
}

// the parent is resolved but not the name, so a selected symlink is
// planned as the link itself
fn _sources(paths: Vec<PathBuf>) -> Result<BTreeSet<PathBuf>, Error> {
    paths
        .into_iter()
        .map(|path| {
            let parent = path.parent().context(RootSnafu)?;
            let parent = parent
                .canonicalize()
                .context(ReadSnafu { path: parent })?;
            let name = path
                .file_name()
                .context(UnnamedSnafu { path: &path })?;
            let source = parent.join(name);
            fs::symlink_metadata(&source)
                .context(ReadSnafu { path: &source })?;
            Ok(source)
        })
        .collect()
}

// a source inside a selected directory already travels with it
fn _outermost(sources: &BTreeSet<PathBuf>) -> Vec<PathBuf> {
    let contains = |ancestor: &PathBuf, path: &PathBuf| {
        ancestor != path
            && path.starts_with(ancestor)
            && fs::symlink_metadata(ancestor)
                .is_ok_and(|meta| meta.is_dir())
    };
    sources
        .iter()
        .filter(|path| {
            !sources.iter().any(|ancestor| contains(ancestor, path))
        })
        .cloned()
        .collect()
}

fn _entry(
    targets: &mut BTreeSet<PathBuf>,
    entry: Entry,
) -> Result<Entry, Error> {
    let Some(target) = &entry.destination else {
        return Ok(entry);
    };
    let source = &entry.source;
    ensure!(
        !target.starts_with(source) && !source.starts_with(target),
        OverlapSnafu { path: source }
    );
    ensure!(
        targets.insert(target.clone()),
        CollisionSnafu { path: target }
    );
    let choice = if fs::symlink_metadata(target).is_ok() {
        Choice::Pending
    } else {
        Choice::Create
    };
    Ok(Entry { choice, ..entry })
}
