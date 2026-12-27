use super::{
    super::Context,
    Error,
    error::{BodySnafu, PartSnafu, UntaggedSnafu, WorkerSnafu},
};
use aws_sdk_s3::{
    Client,
    primitives::{ByteStream, Length},
    types::{ChecksumAlgorithm, CompletedPart},
};
use snafu::{OptionExt, ResultExt};
use std::path::PathBuf;
use tokio::task::{JoinError, JoinSet};

pub(super) struct Parts<'a, 'b> {
    pub context: &'a Context<'b>,
    pub client: &'a Client,
    pub id: &'a str,
    pub part_bytes: u64,
    pub tasks: &'a mut JoinSet<Result<Uploaded, Error>>,
}

pub(super) struct Uploaded {
    _part: CompletedPart,
    _length: u64,
}

struct Part {
    _client: Client,
    _bucket: String,
    _key: String,
    _id: String,
    _path: PathBuf,
    _number: i32,
    _offset: u64,
    _length: u64,
}

struct Finished<'c, 'a> {
    _context: &'c Context<'a>,
    _parts: Vec<CompletedPart>,
    _bytes: u64,
}

type Joined = Result<Result<Uploaded, Error>, JoinError>;

const CONCURRENCY: usize = 4;

pub(super) async fn upload(
    request: Parts<'_, '_>,
) -> Result<Vec<CompletedPart>, Error> {
    let Parts {
        context,
        client,
        id,
        part_bytes,
        tasks,
    } = request;
    let file = context.file;
    let mut finished = Finished {
        _context: context,
        _parts: Vec::new(),
        _bytes: 0,
    };
    let mut offset = 0_u64;
    let mut number = 1_i32;
    while offset < file.bytes {
        if tasks.len() >= CONCURRENCY
            && let Some(joined) = tasks.join_next().await
        {
            finished._add(joined)?;
        }
        let length =
            part_bytes.min(file.bytes.saturating_sub(offset));
        tasks.spawn(_part(Part {
            _client: client.clone(),
            _bucket: file.location.bucket.clone(),
            _key: file.location.key.clone(),
            _id: id.into(),
            _path: file.local.clone(),
            _number: number,
            _offset: offset,
            _length: length,
        }));
        offset = offset.saturating_add(length);
        number = number.saturating_add(1);
    }
    while let Some(joined) = tasks.join_next().await {
        finished._add(joined)?;
    }
    Ok(finished._parts)
}

impl Finished<'_, '_> {
    fn _add(&mut self, joined: Joined) -> Result<(), Error> {
        let uploaded = joined.context(WorkerSnafu)??;
        self._bytes = self._bytes.saturating_add(uploaded._length);
        self._parts.push(uploaded._part);
        self._context.advance(self._bytes);
        Ok(())
    }
}

async fn _part(part: Part) -> Result<Uploaded, Error> {
    let Part {
        _client: client,
        _bucket: bucket,
        _key: key,
        _id: id,
        _path: path,
        _number: number,
        _offset: offset,
        _length: length,
    } = part;
    let body = ByteStream::read_from()
        .path(&path)
        .offset(offset)
        .length(Length::Exact(length))
        .build()
        .await
        .context(BodySnafu {
            number,
            path: &path,
        })?;
    let output = client
        .upload_part()
        .checksum_algorithm(ChecksumAlgorithm::Crc32)
        .bucket(bucket)
        .key(key)
        .upload_id(id)
        .part_number(number)
        .body(body)
        .send()
        .await
        .context(PartSnafu { number })?;
    let etag = output.e_tag().context(UntaggedSnafu { number })?;
    let part = CompletedPart::builder()
        .set_checksum_crc32(
            output.checksum_crc32().map(str::to_owned),
        )
        .part_number(number)
        .e_tag(etag)
        .build();
    Ok(Uploaded {
        _part: part,
        _length: length,
    })
}
