use crate::remote::{Location, Remote};
use aws_sdk_s3::operation::head_object::HeadObjectError;
use error::{
    DestinationSnafu, DuplicateSnafu, EmptySnafu, ExistsSnafu,
    KindSnafu, UntaggedSnafu,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{collections::BTreeSet, fmt::Write, path::PathBuf};

pub use download::validate_destination;
pub use error::Error;

mod download;
mod error;
mod upload;

#[derive(Clone, Copy, Debug)]
pub enum Direction {
    Upload,
    Download,
}

pub enum Request {
    Upload {
        sources: Vec<PathBuf>,
        destination: Location,
    },
    Download {
        sources: Vec<Location>,
        destination: PathBuf,
    },
}

#[derive(Clone, Debug)]
pub struct File {
    pub location: Location,
    pub local: PathBuf,
    pub bytes: u64,
    pub directory: bool,
    pub exists: bool,
    pub etag: Option<String>,
}

pub struct Plan {
    pub direction: Direction,
    pub files: Vec<File>,
}

impl Plan {
    pub async fn prepare(
        remote: &Remote,
        request: Request,
    ) -> Result<Self, Error> {
        let mut plan = match request {
            Request::Upload {
                sources,
                destination,
            } => upload::prepare(sources, &destination)?,
            Request::Download {
                sources,
                destination,
            } => {
                let sources = download::Sources {
                    sources,
                    root: destination,
                };
                download::prepare(remote, sources).await?
            }
        };
        let mut targets = BTreeSet::new();
        for file in &mut plan.files {
            let target = file._target(plan.direction);
            ensure!(
                targets.insert(target.clone()),
                DuplicateSnafu { target }
            );
            match plan.direction {
                Direction::Upload => _collision(remote, file).await?,
                Direction::Download => _occupied(file)?,
            }
        }
        ensure!(!plan.files.is_empty(), EmptySnafu);
        Ok(plan)
    }

    pub fn bytes(&self) -> u64 {
        self.files.iter().map(|file| file.bytes).sum()
    }

    pub fn collisions(&self) -> usize {
        self.files
            .iter()
            .filter(|file| file.exists && !file.directory)
            .count()
    }

    pub fn summary(&self) -> String {
        let mut text = format!(
            "{:?}: {} entries · {} · {} existing files\n",
            self.direction,
            self.files.len(),
            super::human(self.bytes()),
            self.collisions()
        );
        for file in &self.files {
            let _written = writeln!(
                text,
                "{} {} ↔ {}",
                file._status(),
                tui::escape_control(
                    &file.local.display().to_string()
                ),
                tui::escape_control(&file.location.uri())
            );
        }
        text
    }
}

impl File {
    fn _target(&self, direction: Direction) -> String {
        match direction {
            Direction::Upload => self.location.uri(),
            Direction::Download => {
                self.local.to_string_lossy().into()
            }
        }
    }

    const fn _status(&self) -> &'static str {
        if self.exists { "EXISTS" } else { "      " }
    }
}

// the review remembers the existing ETag so the upload can refuse to
// overwrite an object that changed after the user approved it
async fn _collision(
    remote: &Remote,
    file: &mut File,
) -> Result<(), Error> {
    let head = remote
        .bucket(&file.location.bucket)
        .await?
        .head_object()
        .bucket(&file.location.bucket)
        .key(&file.location.key)
        .send()
        .await;
    match head {
        Ok(head) => {
            let etag =
                head.e_tag().with_context(|| UntaggedSnafu {
                    uri: file.location.uri(),
                })?;
            file.exists = true;
            file.etag = Some(etag.into());
        }
        Err(error)
            if error
                .as_service_error()
                .is_some_and(HeadObjectError::is_not_found) => {}
        Err(error) => {
            return Err(error).with_context(|_| DestinationSnafu {
                uri: file.location.uri(),
            });
        }
    }
    Ok(())
}

fn _occupied(file: &mut File) -> Result<(), Error> {
    validate_destination(&file.local)?;
    let exists = file
        .local
        .try_exists()
        .context(ExistsSnafu { path: &file.local })?;
    ensure!(
        !exists || file.directory == file.local.is_dir(),
        KindSnafu { path: &file.local }
    );
    file.exists = exists;
    Ok(())
}
