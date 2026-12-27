use super::{
    Engine, Error, Resource,
    error::{
        CopyTaskSnafu, DestinationSnafu, DownloadSnafu, ExtractSnafu,
        PublishSnafu, RelativePathSnafu, RootsSnafu, StageSnafu,
        WriteSnafu,
    },
};
use bollard::query_parameters::DownloadFromContainerOptionsBuilder;
use futures_util::TryStreamExt;
use nix::fcntl::{AT_FDCWD, RenameFlags, renameat2};
use snafu::{ResultExt, ensure};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use tokio::io::AsyncWriteExt;

pub struct CopyRequest {
    pub container: Resource,
    pub source: String,
    pub destination: PathBuf,
}

impl Engine {
    pub async fn copy_out(
        &self,
        request: CopyRequest,
    ) -> Result<PathBuf, Error> {
        let CopyRequest {
            container,
            source,
            destination,
        } = request;
        ensure!(
            source.starts_with('/'),
            RelativePathSnafu { path: source }
        );
        ensure!(
            destination.is_dir(),
            DestinationSnafu { path: destination }
        );
        let staged = NamedTempFile::new_in(&destination)
            .context(StageSnafu { path: &destination })?;
        let path = staged.path();
        let id = container.id.as_str();
        let mut stream = self._docker.download_from_container(
            id,
            Some(
                DownloadFromContainerOptionsBuilder::default()
                    .path(&source)
                    .build(),
            ),
        );
        let file = staged.reopen().context(WriteSnafu { path })?;
        let mut writer = tokio::fs::File::from_std(file);
        while let Some(chunk) = stream
            .try_next()
            .await
            .context(DownloadSnafu { id, path: &source })?
        {
            writer
                .write_all(&chunk)
                .await
                .context(WriteSnafu { path })?;
        }
        writer.flush().await.context(WriteSnafu { path })?;
        drop(writer);
        tokio::task::spawn_blocking(move || {
            _publish(&staged, &destination)
        })
        .await
        .context(CopyTaskSnafu)?
    }
}

fn _publish(
    archive: &NamedTempFile,
    destination: &Path,
) -> Result<PathBuf, Error> {
    let stage = tempfile::tempdir_in(destination)
        .context(StageSnafu { path: destination })?;
    let file = archive.reopen().context(ExtractSnafu)?;
    tar::Archive::new(file)
        .unpack(stage.path())
        .context(ExtractSnafu)?;
    let roots = fs::read_dir(stage.path())
        .and_then(Iterator::collect::<io::Result<Vec<_>>>)
        .context(ExtractSnafu)?;
    let [root] = roots.as_slice() else {
        return RootsSnafu { count: roots.len() }.fail();
    };
    let target = destination.join(root.file_name());
    // RENAME_NOREPLACE keeps an existing local file safe from the copy
    renameat2(
        AT_FDCWD,
        &root.path(),
        AT_FDCWD,
        &target,
        RenameFlags::RENAME_NOREPLACE,
    )
    .context(PublishSnafu { path: &target })?;
    Ok(target)
}

#[cfg(test)]
#[path = "../../tests/unit/archive.rs"]
mod tests;
