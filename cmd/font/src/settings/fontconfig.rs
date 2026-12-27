use super::{
    Error, Target,
    error::{
        ChangedDuringVerifySnafu, ChangedSnafu, CreateDirSnafu,
        EncodingSnafu, InspectSnafu, LockSnafu, NoFaceSnafu,
        NoParentSnafu, NotFileSnafu, PersistSnafu, ReadSnafu,
        RemoveSnafu, ResolvesSnafu, RestoreFailedSnafu,
        RestoredSnafu, WriteSnafu,
    },
    rule::{self, FontRule},
};
use crate::system;
use snafu::{IntoError, OptionExt, ResultExt, ensure};
use std::{
    fs::{self, File},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::NamedTempFile;

pub struct Plan {
    _target: Target,
    _family: String,
    _path: PathBuf,
    _original: Option<String>,
    _updated: String,
    _before: Vec<(u16, Match)>,
}

pub struct Match {
    families: String,
    style: String,
}

const EMPTY: &str = "<?xml version=\"1.0\"?>\n\
    <!DOCTYPE fontconfig SYSTEM \"urn:fontconfig:fonts.dtd\">\n\
    <fontconfig>\n</fontconfig>\n";

// GTK sans text also shows up at headline size, so that size gets checked too
pub fn sizes(target: Target) -> impl Iterator<Item = u16> {
    [Some(11), matches!(target, Target::Sans).then_some(24)]
        .into_iter()
        .flatten()
}

pub fn resolve(target: Target, size: u16) -> Result<Match, Error> {
    let bytes = system::output(Command::new("fc-match").args([
        "-f",
        "%{family}\x1f%{style[0]}",
        &format!("{}:size={size}", target.label()),
    ]))?;
    let text = String::from_utf8(bytes).context(EncodingSnafu)?;
    let (families, style) =
        text.split_once('\x1f').context(NoFaceSnafu)?;
    Ok(Match {
        families: families.into(),
        style: style.into(),
    })
}

impl Match {
    pub fn label(&self) -> String {
        let family =
            self.families.split(',').next().unwrap_or(&self.families);
        format!("{family} · {}", self.style)
    }
}

impl Plan {
    pub fn prepare(
        target: Target,
        family: &str,
    ) -> Result<Self, Error> {
        let path = super::_config()?.join("fontconfig/fonts.conf");
        let original = _read(&path)?;
        let updated = rule::edit(FontRule {
            text: original.as_deref().unwrap_or(EMPTY),
            target,
            family,
        })?;
        let before = sizes(target)
            .map(|size| Ok((size, resolve(target, size)?)))
            .collect::<Result<_, Error>>()?;
        Ok(Self {
            _target: target,
            _family: family.into(),
            _path: path,
            _original: original,
            _updated: updated,
            _before: before,
        })
    }

    pub fn review(&self) -> String {
        let current = self
            ._before
            .iter()
            .map(|(size, face)| {
                format!(
                    "{size} pt  {} → {}",
                    face.label(),
                    self._family
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            "{}\nPrefer {} for {} before existing fallbacks\n{current}",
            self._path.display(),
            self._family,
            self._target.label()
        )
    }

    // the directory lock keeps two imports from interleaving their writes
    pub fn apply(self) -> Result<String, Error> {
        let path = &self._path;
        let directory =
            path.parent().context(NoParentSnafu { path })?;
        fs::create_dir_all(directory)
            .context(CreateDirSnafu { path: directory })?;
        let lock = File::open(directory)
            .context(LockSnafu { path: directory })?;
        lock.lock().context(LockSnafu { path: directory })?;
        ensure!(
            _read(path)? == self._original,
            ChangedSnafu { path }
        );
        _write(path, &self._updated)?;
        let error = match self._verify() {
            Ok(summary) => return Ok(summary),
            Err(error) => error,
        };
        if let Err(failure) = self._restore() {
            let verify = tui::error_chain(&error);
            return Err(RestoreFailedSnafu { path, verify }
                .into_error(failure));
        }
        Err(RestoredSnafu.into_error(error))
    }

    fn _verify(&self) -> Result<String, Error> {
        let target = self._target.label();
        let verified = sizes(self._target)
            .map(|size| {
                let actual = resolve(self._target, size)?;
                let label = actual.label();
                ensure!(
                    actual
                        .families
                        .split(',')
                        .any(|name| name == self._family),
                    ResolvesSnafu {
                        target,
                        size,
                        actual: label
                    }
                );
                Ok(format!("{size} pt {label}"))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        Ok(format!("{target} → {}", verified.join(" / ")))
    }

    fn _restore(&self) -> Result<(), Error> {
        let path = &self._path;
        ensure!(
            _read(path)?.as_deref() == Some(&self._updated),
            ChangedDuringVerifySnafu { path }
        );
        self._original.as_ref().map_or_else(
            || fs::remove_file(path).context(RemoveSnafu { path }),
            |text| _write(path, text),
        )
    }
}

fn _read(path: &Path) -> Result<Option<String>, Error> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            ensure!(metadata.is_file(), NotFileSnafu { path });
            fs::read_to_string(path)
                .map(Some)
                .context(ReadSnafu { path })
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).context(InspectSnafu { path }),
    }
}

// written beside the target and renamed over it, so readers never see half
fn _write(path: &Path, text: &str) -> Result<(), Error> {
    let directory = path.parent().context(NoParentSnafu { path })?;
    fs::create_dir_all(directory)
        .context(CreateDirSnafu { path: directory })?;
    let mut file = NamedTempFile::new_in(directory)
        .context(WriteSnafu { path })?;
    match fs::metadata(path) {
        Ok(metadata) => file
            .as_file()
            .set_permissions(metadata.permissions())
            .context(WriteSnafu { path })?,
        Err(error) if error.kind() == ErrorKind::NotFound => (),
        Err(error) => {
            return Err(error).context(InspectSnafu { path });
        }
    }
    file.write_all(text.as_bytes())
        .context(WriteSnafu { path })?;
    file.as_file().sync_all().context(WriteSnafu { path })?;
    file.persist(path).context(PersistSnafu { path })?;
    Ok(())
}
