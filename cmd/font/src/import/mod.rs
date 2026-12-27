mod error;

use crate::{
    catalog::{self, Face},
    system,
};
use error::{
    ChangedSnafu, CheckSnafu, CopySnafu, CreateDirSnafu, ExistsSnafu,
    ListSnafu, MissingSnafu, NoFilenameSnafu, NotFileSnafu,
    OpenSnafu, PartialRefreshSnafu, PersistSnafu, RefreshSnafu,
    SameDestinationSnafu, StageSnafu, SyncSnafu,
};
use snafu::{IntoError, OptionExt, ResultExt, ensure};
use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::NamedTempFile;

pub use error::Error;

pub struct Plan {
    _entries: Vec<Entry>,
    _root: PathBuf,
}

pub struct Installed {
    pub files: Vec<PathBuf>,
    pub catalog: Vec<Face>,
}

struct Entry {
    source: PathBuf,
    destination: PathBuf,
    faces: Vec<String>,
}

struct Publish<'a> {
    root: &'a Path,
    count: usize,
    entry: Entry,
    file: NamedTempFile,
}

impl Plan {
    pub fn inspect(files: &[PathBuf]) -> Result<Self, Error> {
        let root = system::xdg("XDG_DATA_HOME", ".local/share")?
            .join("fonts");
        let entries = files
            .iter()
            .map(|path| _inspect(path, &root))
            .collect::<Result<Vec<_>, _>>()?;
        let destinations = entries
            .iter()
            .map(|entry| &entry.destination)
            .collect::<BTreeSet<_>>();
        ensure!(
            destinations.len() == entries.len(),
            SameDestinationSnafu
        );
        Ok(Self {
            _entries: entries,
            _root: root,
        })
    }

    pub fn review(&self) -> String {
        self._entries
            .iter()
            .map(|entry| {
                format!(
                    "{}\n  → {}",
                    entry.faces.join(", "),
                    entry.destination.display()
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    // every file is staged and checked before the first one is published
    pub fn install(self) -> Result<Installed, Error> {
        fs::create_dir_all(&self._root)
            .context(CreateDirSnafu { path: &self._root })?;
        let staged = self
            ._entries
            .iter()
            .map(|entry| _stage(entry, &self._root))
            .collect::<Result<Vec<_>, _>>()?;
        // collecting stops at the first failure, so the index counts
        // the files already published
        let installed = self
            ._entries
            .into_iter()
            .zip(staged)
            .enumerate()
            .map(|(count, (entry, file))| {
                _publish(Publish {
                    root: &self._root,
                    count,
                    entry,
                    file,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        _refresh(&self._root).context(RefreshSnafu)?;
        let catalog = catalog::list().context(ListSnafu)?;
        let files = installed
            .iter()
            .map(|path| _visible(path, &catalog))
            .collect::<Result<_, _>>()?;
        Ok(Installed { files, catalog })
    }
}

fn _inspect(path: &Path, root: &Path) -> Result<Entry, Error> {
    let name = path.file_name().context(NoFilenameSnafu { path })?;
    let source = path.canonicalize().context(OpenSnafu { path })?;
    ensure!(source.is_file(), NotFileSnafu { path: &source });
    let destination = root.join(name);
    match destination.symlink_metadata() {
        Ok(_) => return ExistsSnafu { path: destination }.fail(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => (),
        Err(error) => {
            return Err(error)
                .context(CheckSnafu { path: destination });
        }
    }
    let faces =
        _labels(&catalog::scan(&source)?).into_iter().collect();
    Ok(Entry {
        source,
        destination,
        faces,
    })
}

// the staged copy has to hold exactly the faces the user reviewed
fn _stage(
    entry: &Entry,
    root: &Path,
) -> Result<NamedTempFile, Error> {
    let path = &entry.source;
    let mut file = NamedTempFile::new_in(root)
        .context(StageSnafu { path: root })?;
    fs::File::open(path)
        .and_then(|mut source| {
            io::copy(&mut source, file.as_file_mut())
        })
        .context(CopySnafu { path })?;
    let faces = _labels(&catalog::scan(file.path())?);
    ensure!(faces.iter().eq(&entry.faces), ChangedSnafu { path });
    file.as_file().sync_all().context(SyncSnafu { path })?;
    Ok(file)
}

fn _labels(faces: &[Face]) -> BTreeSet<String> {
    faces.iter().map(Face::label).collect()
}

// files already published stay, so Fontconfig has to learn about them
fn _publish(publish: Publish<'_>) -> Result<PathBuf, Error> {
    let Publish {
        root,
        count,
        entry,
        file,
    } = publish;
    let Err(error) = file.persist_noclobber(&entry.destination)
    else {
        return Ok(entry.destination);
    };
    if count != 0
        && let Err(refresh) = _refresh(root)
    {
        return Err(PartialRefreshSnafu.into_error(refresh));
    }
    let path = entry.destination;
    Err(PersistSnafu { count, path }.into_error(error.error))
}

fn _refresh(directory: &Path) -> Result<(), system::Error> {
    system::output(
        Command::new("fc-cache").arg("-f").arg(directory),
    )?;
    Ok(())
}

fn _visible(path: &Path, faces: &[Face]) -> Result<PathBuf, Error> {
    let canonical =
        path.canonicalize().context(OpenSnafu { path })?;
    faces
        .iter()
        .find(|face| {
            face.file == path
                || face.file.file_name() == path.file_name()
                    && face
                        .file
                        .canonicalize()
                        .is_ok_and(|file| file == canonical)
        })
        .map(|face| face.file.clone())
        .context(MissingSnafu { path })
}
