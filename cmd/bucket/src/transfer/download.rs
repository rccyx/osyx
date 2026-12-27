use super::{
    Context, Error,
    error::{
        BodySnafu, BufferSnafu, ChangedSnafu, DirectorySnafu,
        DownloadCancelledSnafu, HeadSnafu, MismatchSnafu,
        OverrunSnafu, ParentlessSnafu, PersistSnafu, RangeSnafu,
        ShortSnafu, SizeSnafu, TemporarySnafu, UnrangedSnafu,
        UnsizedSnafu, UntaggedSnafu, WriteSnafu,
    },
    plan,
};
use crate::remote::Remote;
use aws_sdk_s3::primitives::ByteStream;
use snafu::{OptionExt, ResultExt, ensure};
use std::{io::SeekFrom, time::Duration};
use tokio::{
    fs,
    io::{AsyncRead, AsyncReadExt, AsyncSeekExt, AsyncWriteExt},
};

struct Download<'a, 'b> {
    _context: &'a Context<'b>,
    _output: fs::File,
}

struct Range<'a, 'b> {
    _context: &'a Context<'b>,
    _etag: &'a str,
    _offset: u64,
    _end: u64,
}

struct RangeWrite<'a, 'range> {
    _output: &'a mut fs::File,
    _range: Range<'range, 'range>,
}

struct BodyWrite<'a, 'range> {
    _output: &'a mut fs::File,
    _range: &'a Range<'range, 'range>,
}

const RANGE: u64 = 16 * 1024 * 1024;

pub(super) async fn run(
    remote: &Remote,
    context: &Context<'_>,
) -> Result<(), Error> {
    let path = &context.file.local;
    plan::validate_destination(path)?;
    if context.file.directory {
        fs::create_dir_all(path)
            .await
            .context(DirectorySnafu { path })?;
        return Ok(());
    }
    let parent = path.parent().context(ParentlessSnafu { path })?;
    fs::create_dir_all(parent)
        .await
        .context(DirectorySnafu { path: parent })?;
    let temporary = tempfile::NamedTempFile::new_in(parent)
        .context(TemporarySnafu { path: parent })?;
    let output = temporary
        .reopen()
        .context(TemporarySnafu { path: parent })?;
    let download = Download {
        _context: context,
        _output: fs::File::from_std(output),
    };
    tokio::select! {
        biased;
        () = context.cancel.cancelled() => {
            return DownloadCancelledSnafu.fail();
        }
        fetched = _download(remote, download) => fetched?,
    }
    // the destination is only replaced once every byte is verified
    let persisted = if context.overwrite {
        temporary.persist(path)
    } else {
        temporary.persist_noclobber(path)
    };
    persisted.context(PersistSnafu { path })?;
    Ok(())
}

async fn _download(
    remote: &Remote,
    download: Download<'_, '_>,
) -> Result<(), Error> {
    let Download {
        _context: context,
        _output: mut output,
    } = download;
    let file = context.file;
    let uri = file.location.uri();
    let head = remote
        .bucket(&file.location.bucket)
        .await?
        .head_object()
        .bucket(&file.location.bucket)
        .key(&file.location.key)
        .send()
        .await
        .context(HeadSnafu { uri: &uri })?;
    let length =
        head.content_length().context(UnsizedSnafu { uri: &uri })?;
    let size =
        u64::try_from(length).context(SizeSnafu { uri: &uri })?;
    let etag = head.e_tag().context(UntaggedSnafu { uri: &uri })?;
    // ranges from two versions of one object would splice a corrupt file
    ensure!(
        size == file.bytes
            && file
                .etag
                .as_deref()
                .is_none_or(|expected| expected == etag),
        ChangedSnafu { uri: &uri }
    );
    let mut offset = 0;
    while offset < size {
        let end = offset.saturating_add(RANGE).min(size);
        let range = Range {
            _context: context,
            _etag: etag,
            _offset: offset,
            _end: end,
        };
        _range(
            remote,
            RangeWrite {
                _output: &mut output,
                _range: range,
            },
        )
        .await?;
        offset = end;
    }
    output
        .sync_all()
        .await
        .context(WriteSnafu { path: &file.local })?;
    let written = output
        .metadata()
        .await
        .context(WriteSnafu { path: &file.local })?
        .len();
    ensure!(written == size, MismatchSnafu { path: &file.local });
    Ok(())
}

// only a broken body is retried, a refused request fails right away
async fn _range(
    remote: &Remote,
    write: RangeWrite<'_, '_>,
) -> Result<(), Error> {
    let RangeWrite {
        _output: output,
        _range: range,
    } = write;
    let path = &range._context.file.local;
    for attempt in 0_u32..4 {
        output
            .set_len(range._offset)
            .await
            .context(WriteSnafu { path })?;
        output
            .seek(SeekFrom::Start(range._offset))
            .await
            .context(WriteSnafu { path })?;
        let body = _request(remote, &range).await?;
        let copied = _copy(
            body.into_async_read(),
            BodyWrite {
                _output: output,
                _range: &range,
            },
        )
        .await;
        match copied {
            Ok(()) => return Ok(()),
            Err(error) if attempt == 3 => return Err(error),
            Err(_) => {
                tokio::time::sleep(Duration::from_secs(
                    1_u64 << attempt,
                ))
                .await;
            }
        }
    }
    Ok(())
}

async fn _request(
    remote: &Remote,
    range: &Range<'_, '_>,
) -> Result<ByteStream, Error> {
    let file = range._context.file;
    let last = range._end.saturating_sub(1);
    let response = remote
        .bucket(&file.location.bucket)
        .await?
        .get_object()
        .bucket(&file.location.bucket)
        .key(&file.location.key)
        .if_match(range._etag)
        .range(format!("bytes={}-{last}", range._offset))
        .send()
        .await
        .with_context(|_| RangeSnafu {
            uri: file.location.uri(),
        })?;
    let expected =
        format!("bytes {}-{last}/{}", range._offset, file.bytes);
    ensure!(
        response.content_range() == Some(expected.as_str()),
        UnrangedSnafu {
            uri: file.location.uri()
        }
    );
    Ok(response.body)
}

async fn _copy(
    mut input: impl AsyncRead + Unpin,
    write: BodyWrite<'_, '_>,
) -> Result<(), Error> {
    let BodyWrite {
        _output: output,
        _range: range,
    } = write;
    let file = range._context.file;
    let mut buffer = vec![0_u8; 64 * 1024];
    let mut bytes = range._offset;
    loop {
        let count =
            input.read(&mut buffer).await.with_context(|_| {
                BodySnafu {
                    uri: file.location.uri(),
                }
            })?;
        if count == 0 {
            break;
        }
        let chunk = buffer.get(..count).context(BufferSnafu)?;
        bytes = bytes
            .saturating_add(u64::try_from(count).unwrap_or(u64::MAX));
        ensure!(
            bytes <= range._end,
            OverrunSnafu {
                uri: file.location.uri()
            }
        );
        output
            .write_all(chunk)
            .await
            .context(WriteSnafu { path: &file.local })?;
        range._context.advance(bytes);
    }
    ensure!(
        bytes == range._end,
        ShortSnafu {
            uri: file.location.uri()
        }
    );
    Ok(())
}
