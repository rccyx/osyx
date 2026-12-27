use crate::gpg::{self, Cause, Gpg, Input, Mode};
use error::{
    DuplicateSnafu, EmptySnafu, InspectSnafu, KindSnafu, NameSnafu,
    NestedSnafu, ResolveSnafu, StageSnafu, SuffixSnafu,
};
use snafu::{OptionExt, ResultExt, ensure};
use source::{Removal, Source};
use std::{
    collections::BTreeSet,
    ffi::OsStr,
    io::Seek,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::{ChildStdin, Stdio},
};
use tempfile::NamedTempFile;

pub use error::Error;
pub use preview::{Preview, view};

mod archive;
mod error;
mod preview;
mod source;
mod stage;

pub struct Job {
    pub source: PathBuf,
    pub output: PathBuf,
    _directory: bool,
}

pub struct Restore {
    pub source: PathBuf,
    pub file: PathBuf,
    pub directory: Option<PathBuf>,
}

#[derive(Clone, Copy)]
pub struct Encryption<'a> {
    pub job: &'a Job,
    pub mode: &'a Mode,
}

#[derive(Clone, Copy)]
pub struct Signing<'a> {
    pub path: &'a Path,
    pub signer: Option<&'a str>,
    pub clear: bool,
}

#[derive(Clone, Copy)]
pub struct Verification<'a> {
    pub signature: &'a Path,
    pub source: Option<&'a Path>,
}

type Fed = fn(ChildStdin) -> Result<(), Cause>;

pub fn label(path: &Path, base: &Path) -> String {
    let relative = path.strip_prefix(base).unwrap_or(path);
    tui::escape_control(&relative.to_string_lossy())
}

pub fn plan(paths: &[PathBuf]) -> Result<Vec<Job>, Error> {
    let mut targets = BTreeSet::new();
    let jobs = paths
        .iter()
        .map(|path| _job(path, &mut targets))
        .collect::<Result<Vec<_>, _>>()?;
    let sources: BTreeSet<_> =
        jobs.iter().map(|job| job.source.as_path()).collect();
    for job in &jobs {
        let nested = job
            .source
            .ancestors()
            .skip(1)
            .any(|path| sources.contains(path));
        ensure!(!nested, NestedSnafu { path: &job.source });
    }
    Ok(jobs)
}

pub fn encrypt(
    gpg: &Gpg<'_>,
    encryption: Encryption<'_>,
) -> Result<(), Error> {
    let Encryption { job, mode } = encryption;
    let source = Source::capture(&job.source, job._directory)?;
    let stage = NamedTempFile::new_in(stage::parent(&job.output))
        .context(StageSnafu { path: &job.output })?;
    let output =
        stage.reopen().context(StageSnafu { path: &job.output })?;
    let input = if job._directory {
        None
    } else {
        Some(source.open(&job.source)?)
    };
    let pack = |stdin| {
        archive::pack(&job.source, stdin).map_err(Cause::from)
    };
    match input {
        None => gpg::encrypt(
            gpg,
            gpg::Encrypt {
                mode,
                source: Input::Archive(pack),
                output,
            },
        )?,
        Some(file) => gpg::encrypt(
            gpg,
            gpg::Encrypt {
                mode,
                source: Input::<Fed>::File(file),
                output,
            },
        )?,
    }
    _written(&stage, &job.output)?;
    gpg.proceed()?;
    stage::publish(stage, &job.output)?;
    source.remove(Removal {
        path: &job.source,
        directory: job._directory,
        output: &job.output,
    })
}

pub fn decrypt(
    gpg: &Gpg<'_>,
    job: &Restore,
) -> Result<PathBuf, Error> {
    let path = &job.source;
    let source = Source::capture(path, false)?;
    let input = source.open(path)?;
    let mut plaintext = NamedTempFile::new_in(stage::parent(path))
        .context(StageSnafu { path })?;
    let output = plaintext.reopen().context(StageSnafu { path })?;
    let directory = gpg::decrypt(
        gpg,
        gpg::Decryption {
            source: input,
            output: output.into(),
        },
    )?;
    gpg.proceed()?;
    let output = if directory {
        let destination = job.directory.as_ref().unwrap_or(&job.file);
        stage::available(destination)?;
        plaintext
            .as_file_mut()
            .rewind()
            .context(StageSnafu { path })?;
        archive::restore(
            archive::ArchiveTarget {
                source: plaintext.into_file(),
                destination,
            },
            || gpg.proceed(),
        )?;
        destination
    } else {
        stage::publish(plaintext, &job.file)?;
        &job.file
    };
    source.remove(Removal {
        path,
        directory: false,
        output,
    })?;
    Ok(output.clone())
}

pub fn decrypt_stdout(
    gpg: &Gpg<'_>,
    path: &Path,
) -> Result<(), Error> {
    gpg::decrypt(
        gpg,
        gpg::Decryption {
            source: stage::open(path)?,
            output: Stdio::inherit(),
        },
    )?;
    Ok(())
}

pub fn inspect(
    gpg: &Gpg<'_>,
    path: &Path,
) -> Result<&'static str, Error> {
    Ok(gpg::inspect(gpg, stage::open(path)?)?.label())
}

pub fn sign(
    gpg: &Gpg<'_>,
    signing: Signing<'_>,
) -> Result<PathBuf, Error> {
    let Signing {
        path,
        signer,
        clear,
    } = signing;
    // opening first rejects symlinks, fifos and directories up front
    drop(stage::open(path)?);
    let output = _append(path, if clear { ".asc" } else { ".sig" })?;
    stage::available(&output)?;
    let stage = NamedTempFile::new_in(stage::parent(path))
        .context(StageSnafu { path })?;
    gpg::sign(
        gpg,
        gpg::Signing {
            source: path,
            output: stage.reopen().context(StageSnafu { path })?,
            signer,
            clear,
        },
    )?;
    _written(&stage, &output)?;
    gpg.proceed()?;
    stage::publish(stage, &output)?;
    Ok(output)
}

pub fn verify(
    gpg: &Gpg<'_>,
    verification: Verification<'_>,
) -> Result<String, Error> {
    let Verification { signature, source } = verification;
    drop(stage::open(signature)?);
    let inferred = _strip(signature, &[".sig"]);
    let source = source.or(inferred.as_deref());
    if let Some(source) = source {
        drop(stage::open(source)?);
    }
    Ok(gpg::verify(gpg, gpg::Verification { signature, source })?)
}

impl Restore {
    pub fn plan(path: &Path) -> Result<Self, Error> {
        let file = _strip(path, &[".gpg", ".asc"])
            .context(SuffixSnafu { path })?;
        let directory = _strip(&file, &[".tar"]);
        drop(stage::open(path)?);
        Ok(Self {
            source: path.to_path_buf(),
            file,
            directory,
        })
    }

    pub fn describe(&self, base: &Path) -> String {
        let pair = format!(
            "{} → {}",
            label(&self.source, base),
            label(&self.file, base)
        );
        match &self.directory {
            Some(directory) => format!(
                "{pair} or {} (directory archive)",
                label(directory, base)
            ),
            None => pair,
        }
    }
}

fn _job(
    path: &Path,
    targets: &mut BTreeSet<PathBuf>,
) -> Result<Job, Error> {
    let path = path.components().collect::<PathBuf>();
    let source =
        path.canonicalize().context(ResolveSnafu { path: &path })?;
    let kind = path
        .symlink_metadata()
        .context(InspectSnafu { path: &path })?
        .file_type();
    ensure!(
        kind.is_dir() || kind.is_file(),
        KindSnafu { path: &path }
    );
    let suffix = if kind.is_dir() { ".tar.gpg" } else { ".gpg" };
    let output = _append(&source, suffix)?;
    stage::available(&output)?;
    ensure!(
        targets.insert(output.clone()),
        DuplicateSnafu { path: &output }
    );
    Ok(Job {
        source,
        output,
        _directory: kind.is_dir(),
    })
}

// GnuPG can exit cleanly without writing, an empty output never ships
fn _written(
    stage: &NamedTempFile,
    output: &Path,
) -> Result<(), Error> {
    let size = stage
        .as_file()
        .metadata()
        .context(InspectSnafu { path: stage.path() })?
        .len();
    ensure!(size > 0, EmptySnafu { path: output });
    Ok(())
}

fn _append(path: &Path, suffix: &str) -> Result<PathBuf, Error> {
    let mut name =
        path.file_name().context(NameSnafu { path })?.to_os_string();
    name.push(suffix);
    Ok(path.with_file_name(name))
}

fn _strip(path: &Path, suffixes: &[&str]) -> Option<PathBuf> {
    let name = path.file_name()?.as_bytes();
    let name = suffixes
        .iter()
        .find_map(|suffix| name.strip_suffix(suffix.as_bytes()))?;
    if name.is_empty() || matches!(name, b"." | b"..") {
        return None;
    }
    Some(path.with_file_name(OsStr::from_bytes(name)))
}
