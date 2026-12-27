use super::Context;
use crate::remote::Remote;
use aws_sdk_s3::{
    Client,
    primitives::ByteStream,
    types::{
        ChecksumAlgorithm, CompletedMultipartUpload, CompletedPart,
    },
};
use error::{
    AbandonedSnafu, CancelledSnafu, CapacitySnafu, ChangedSnafu,
    CompleteSnafu, MovedSnafu, PutSnafu, ReadSnafu, ResizedSnafu,
    StartSnafu, UnidentifiedSnafu,
};
use snafu::{IntoError, OptionExt, ResultExt, ensure};
use std::{path::Path, time::SystemTime};
use tokio::task::JoinSet;

pub use error::Error;

mod error;
mod parts;
#[cfg(test)]
#[path = "../../../tests/unit/multipart.rs"]
mod tests;

#[derive(Eq, PartialEq)]
struct Stat {
    _len: u64,
    _modified: SystemTime,
}

struct Multipart<'a, 'b> {
    _context: &'a Context<'b>,
    _client: &'a Client,
    _id: &'a str,
    _part_bytes: u64,
    _before: Stat,
}

const MIB: u64 = 1024 * 1024;

pub(super) async fn run(
    remote: &Remote,
    context: &Context<'_>,
) -> Result<(), Error> {
    let file = context.file;
    if file.directory {
        if !file.exists {
            remote.mkdir(&file.location).await?;
        }
        return Ok(());
    }
    let before = _stat(&file.local).await?;
    ensure!(
        before._len == file.bytes,
        ResizedSnafu { path: &file.local }
    );
    let client = remote.bucket(&file.location.bucket).await?;
    if before._len < 8 * MIB {
        return _small(&client, context).await;
    }
    let part_bytes = part_bytes(before._len)?;
    let created = client
        .create_multipart_upload()
        .checksum_algorithm(ChecksumAlgorithm::Crc32)
        .bucket(&file.location.bucket)
        .key(&file.location.key)
        .send()
        .await
        .with_context(|_| StartSnafu {
            uri: file.location.uri(),
        })?;
    let id =
        created.upload_id().with_context(|| UnidentifiedSnafu {
            uri: file.location.uri(),
        })?;
    let uploaded = _multipart(Multipart {
        _context: context,
        _client: &client,
        _id: id,
        _part_bytes: part_bytes,
        _before: before,
    })
    .await;
    let Err(error) = uploaded else {
        return Ok(());
    };
    let cleanup = client
        .abort_multipart_upload()
        .bucket(&file.location.bucket)
        .key(&file.location.key)
        .upload_id(id)
        .send()
        .await;
    match cleanup {
        Ok(_) => Err(error),
        Err(cleanup) => Err(AbandonedSnafu {
            id,
            cleanup: Box::new(cleanup),
        }
        .into_error(error)),
    }
}

// S3 caps an upload at 10,000 parts of at most 5 GiB each
pub(super) fn part_bytes(bytes: u64) -> Result<u64, Error> {
    let part = bytes
        .div_ceil(10_000)
        .max(64 * MIB)
        .div_ceil(MIB)
        .saturating_mul(MIB);
    ensure!(part <= 5 * 1024 * MIB, CapacitySnafu { bytes });
    Ok(part)
}

async fn _small(
    client: &Client,
    context: &Context<'_>,
) -> Result<(), Error> {
    let file = context.file;
    let before = _stat(&file.local).await?;
    let bytes = tokio::fs::read(&file.local)
        .await
        .context(ReadSnafu { path: &file.local })?;
    let after = _stat(&file.local).await?;
    ensure!(
        before == after
            && u64::try_from(bytes.len())
                .is_ok_and(|len| len == file.bytes),
        ChangedSnafu { path: &file.local }
    );
    let request = client
        .put_object()
        .bucket(&file.location.bucket)
        .key(&file.location.key)
        .body(ByteStream::from(bytes));
    // conditional writes refuse to clobber an object that changed after
    // the user reviewed it
    let request = if context.overwrite && file.exists {
        request.set_if_match(file.etag.clone())
    } else {
        request.if_none_match("*")
    };
    tokio::select! {
        biased;
        () = context.cancel.cancelled() => return CancelledSnafu.fail(),
        sent = request.send() => {
            sent.with_context(|_| PutSnafu { uri: file.location.uri() })?;
        }
    }
    context.advance(file.bytes);
    Ok(())
}

async fn _multipart(request: Multipart<'_, '_>) -> Result<(), Error> {
    let Multipart {
        _context: context,
        _client: client,
        _id: id,
        _part_bytes: part_bytes,
        _before: before,
    } = request;
    let file = context.file;
    let mut tasks = JoinSet::new();
    let parts = parts::Parts {
        context,
        client,
        id,
        part_bytes,
        tasks: &mut tasks,
    };
    let uploaded = tokio::select! {
        biased;
        () = context.cancel.cancelled() => CancelledSnafu.fail(),
        uploaded = parts::upload(parts) => uploaded,
    };
    tasks.shutdown().await;
    let mut completed = uploaded?;
    let after = _stat(&file.local).await?;
    ensure!(after == before, MovedSnafu { path: &file.local });
    completed.sort_by_key(CompletedPart::part_number);
    let finish = client
        .complete_multipart_upload()
        .bucket(&file.location.bucket)
        .key(&file.location.key)
        .upload_id(id)
        .multipart_upload(
            CompletedMultipartUpload::builder()
                .set_parts(Some(completed))
                .build(),
        );
    let finish = if context.overwrite && file.exists {
        finish.set_if_match(file.etag.clone())
    } else {
        finish.if_none_match("*")
    };
    finish.send().await.with_context(|_| CompleteSnafu {
        uri: file.location.uri(),
    })?;
    Ok(())
}

async fn _stat(path: &Path) -> Result<Stat, Error> {
    let metadata = tokio::fs::metadata(path)
        .await
        .context(ReadSnafu { path })?;
    Ok(Stat {
        _len: metadata.len(),
        _modified: metadata.modified().context(ReadSnafu { path })?,
    })
}
