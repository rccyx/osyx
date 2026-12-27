use super::{
    Error, Remote,
    error::{
        DetailsSnafu, ExpandSnafu, ListObjectsSnafu,
        MissingBucketSnafu, MissingSnafu, SizeSnafu,
    },
};
use aws_sdk_s3::{
    Client,
    types::{CommonPrefix, Object},
};
use snafu::{OptionExt, ResultExt, ensure};
use std::collections::HashMap;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Location {
    pub bucket: String,
    pub key: String,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub key: String,
    pub directory: bool,
    pub size: u64,
    pub modified: String,
    pub etag: Option<String>,
}

pub struct Page {
    pub entries: Vec<Entry>,
    pub next: Option<String>,
}

pub struct Listing<'a> {
    pub location: &'a Location,
    pub token: Option<String>,
}

impl Location {
    pub fn parse(text: &str) -> Result<Self, Error> {
        let text = text.strip_prefix("s3://").unwrap_or(text);
        let (bucket, key) =
            text.split_once('/').unwrap_or((text, ""));
        ensure!(!bucket.is_empty(), MissingBucketSnafu);
        Ok(Self {
            bucket: bucket.into(),
            key: key.into(),
        })
    }

    pub fn uri(&self) -> String {
        format!("s3://{}/{}", self.bucket, self.key)
    }

    pub fn parent(&self) -> Self {
        if self.key.is_empty() {
            return Self::default();
        }
        let key = self
            .key
            .trim_end_matches('/')
            .rsplit_once('/')
            .map_or_else(String::new, |(parent, _)| {
                format!("{parent}/")
            });
        Self {
            bucket: self.bucket.clone(),
            key,
        }
    }
}

impl Remote {
    pub async fn page(
        &self,
        listing: Listing<'_>,
    ) -> Result<Page, Error> {
        let Listing { location, token } = listing;
        if location.bucket.is_empty() {
            return self.bucket_page(token).await;
        }
        let output = self
            .bucket(&location.bucket)
            .await?
            .list_objects_v2()
            .bucket(&location.bucket)
            .prefix(&location.key)
            .delimiter("/")
            .set_continuation_token(token)
            .max_keys(1000)
            .send()
            .await
            .with_context(|_| ListObjectsSnafu {
                uri: location.uri(),
            })?;
        let mut entries = Vec::new();
        for prefix in output.common_prefixes() {
            entries.push(_folder(prefix, location)?);
        }
        // the prefix's own folder marker isn't a child of itself
        let children = output.contents().iter().filter(|object| {
            object.key() != Some(location.key.as_str())
        });
        for object in children {
            entries.push(_object(object, location)?);
        }
        entries.sort_by(|a, b| {
            b.directory
                .cmp(&a.directory)
                .then_with(|| a.name.cmp(&b.name))
        });
        Ok(Page {
            entries,
            next: output.next_continuation_token().map(str::to_owned),
        })
    }

    pub async fn objects(
        &self,
        location: &Location,
    ) -> Result<Vec<Entry>, Error> {
        let client = self.bucket(&location.bucket).await?;
        _expand(&client, location).await
    }

    pub async fn details(
        &self,
        location: &Location,
    ) -> Result<String, Error> {
        let head = self
            .bucket(&location.bucket)
            .await?
            .head_object()
            .bucket(&location.bucket)
            .key(&location.key)
            .send()
            .await
            .with_context(|_| DetailsSnafu {
                uri: location.uri(),
            })?;
        Ok(format!(
            "{}\nSize: {}\nModified: {}\nETag: {}\nType: {}\n\
             Storage: {}\nEncryption: {}\nVersion: {}\nMetadata: {}",
            location.uri(),
            head.content_length().map_or_else(
                || "unknown".into(),
                |bytes| format!("{bytes} bytes")
            ),
            head.last_modified().map_or_else(
                || "unknown".into(),
                ToString::to_string
            ),
            head.e_tag().unwrap_or("unknown"),
            head.content_type().unwrap_or("unknown"),
            head.storage_class()
                .map_or("STANDARD", |class| class.as_str()),
            head.server_side_encryption()
                .map_or("provider default", |kind| kind.as_str()),
            head.version_id().unwrap_or("none"),
            _metadata(head.metadata())
        ))
    }
}

async fn _expand(
    client: &Client,
    location: &Location,
) -> Result<Vec<Entry>, Error> {
    let mut entries = Vec::new();
    let mut token = None;
    loop {
        let output = client
            .list_objects_v2()
            .bucket(&location.bucket)
            .prefix(&location.key)
            .set_continuation_token(token)
            .send()
            .await
            .with_context(|_| ExpandSnafu {
                uri: location.uri(),
            })?;
        let page = output
            .contents()
            .iter()
            .map(_expanded)
            .collect::<Result<Vec<_>, _>>()?;
        entries.extend(page);
        token = output.next_continuation_token().map(str::to_owned);
        if token.is_none() {
            return Ok(entries);
        }
    }
}

fn _folder(
    prefix: &CommonPrefix,
    location: &Location,
) -> Result<Entry, Error> {
    let key = prefix.prefix().context(MissingSnafu {
        field: "listing prefix",
    })?;
    Ok(Entry {
        name: key.strip_prefix(&location.key).unwrap_or(key).into(),
        key: key.into(),
        directory: true,
        size: 0,
        modified: String::new(),
        etag: None,
    })
}

fn _object(
    object: &Object,
    location: &Location,
) -> Result<Entry, Error> {
    let key = object.key().context(MissingSnafu {
        field: "object key",
    })?;
    Ok(Entry {
        name: key.strip_prefix(&location.key).unwrap_or(key).into(),
        key: key.into(),
        directory: false,
        size: _size(object, key)?,
        etag: object.e_tag().map(str::to_owned),
        modified: object
            .last_modified()
            .map(ToString::to_string)
            .unwrap_or_default(),
    })
}

fn _expanded(object: &Object) -> Result<Entry, Error> {
    let key = object.key().context(MissingSnafu {
        field: "object key",
    })?;
    Ok(Entry {
        name: key.into(),
        key: key.into(),
        directory: key.ends_with('/'),
        size: _size(object, key)?,
        modified: String::new(),
        etag: object.e_tag().map(str::to_owned),
    })
}

fn _size(object: &Object, key: &str) -> Result<u64, Error> {
    let size = object.size().context(MissingSnafu {
        field: "object size",
    })?;
    u64::try_from(size).context(SizeSnafu { key })
}

fn _metadata(metadata: Option<&HashMap<String, String>>) -> String {
    let Some(metadata) = metadata.filter(|pairs| !pairs.is_empty())
    else {
        return "none".into();
    };
    let mut pairs: Vec<_> = metadata
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect();
    pairs.sort();
    tui::escape_control(&pairs.join(", "))
}
