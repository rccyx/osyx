use super::{
    Error, Location, Remote,
    error::{
        AbortUploadSnafu, BucketKeySnafu, DeleteBucketSnafu,
        DeleteObjectsSnafu, ListUploadsSnafu, ListVersionsSnafu,
        MissingSnafu, MixedBucketsSnafu, NothingSelectedSnafu,
        RequestSnafu, UndeletedSnafu, VersioningSnafu,
    },
};
use aws_sdk_s3::{
    Client,
    types::{
        Delete, DeleteMarkerEntry, MultipartUpload, ObjectIdentifier,
        ObjectVersion,
    },
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{collections::BTreeSet, fmt::Write};

pub enum Target {
    Objects(Vec<Location>),
    Bucket(String),
}

pub struct Upload {
    pub key: String,
    pub id: String,
}

pub struct Deletion {
    pub bucket: String,
    pub objects: Vec<ObjectIdentifier>,
    pub uploads: Vec<Upload>,
    pub remove_bucket: bool,
    pub confirmation: String,
}

impl Deletion {
    pub fn summary(&self) -> String {
        let mut text = format!(
            "{}\n{} object entries · {} unfinished uploads\n",
            self.bucket,
            self.objects.len(),
            self.uploads.len()
        );
        if self.remove_bucket {
            text.push_str(
                "DELETE THIS BUCKET AND ITS CONTENTS. \
                 This can permanently remove your files.\n",
            );
        } else {
            text.push_str("Delete the following objects:\n");
        }
        for object in &self.objects {
            text.push_str(&_line(object));
        }
        let _written =
            write!(text, "\nType {} to confirm", self.confirmation);
        text
    }
}

impl Remote {
    pub async fn plan_delete(
        &self,
        target: Target,
    ) -> Result<Deletion, Error> {
        match target {
            Target::Bucket(bucket) => {
                self._bucket_deletion(bucket).await
            }
            Target::Objects(locations) => {
                self._object_deletion(locations).await
            }
        }
    }

    pub async fn delete(&self, plan: &Deletion) -> Result<(), Error> {
        let client = self.bucket(&plan.bucket).await?;
        for objects in plan.objects.chunks(1000) {
            let request = Delete::builder()
                .set_objects(Some(objects.to_vec()))
                .quiet(true)
                .build()
                .context(RequestSnafu)?;
            let output = client
                .delete_objects()
                .bucket(&plan.bucket)
                .delete(request)
                .send()
                .await
                .context(DeleteObjectsSnafu {
                    bucket: &plan.bucket,
                })?;
            ensure!(
                output.errors().is_empty(),
                UndeletedSnafu {
                    bucket: &plan.bucket,
                    errors: output.errors().to_vec()
                }
            );
        }
        for upload in &plan.uploads {
            client
                .abort_multipart_upload()
                .bucket(&plan.bucket)
                .key(&upload.key)
                .upload_id(&upload.id)
                .send()
                .await
                .context(AbortUploadSnafu { key: &upload.key })?;
        }
        if !plan.remove_bucket {
            return Ok(());
        }
        client
            .delete_bucket()
            .bucket(&plan.bucket)
            .send()
            .await
            .context(DeleteBucketSnafu {
                bucket: &plan.bucket,
            })?;
        self._regions.lock().await.remove(&plan.bucket);
        Ok(())
    }

    async fn _object_deletion(
        &self,
        locations: Vec<Location>,
    ) -> Result<Deletion, Error> {
        let bucket = locations
            .first()
            .context(NothingSelectedSnafu)?
            .bucket
            .clone();
        let mut keys = BTreeSet::new();
        for location in locations {
            ensure!(location.bucket == bucket, MixedBucketsSnafu);
            ensure!(!location.key.is_empty(), BucketKeySnafu);
            keys.extend(self._keys(location).await?);
        }
        let objects = keys
            .iter()
            .map(|key| _identifier(key, None))
            .collect::<Result<_, _>>()?;
        Ok(Deletion {
            bucket,
            objects,
            uploads: Vec::new(),
            remove_bucket: false,
            confirmation: "DELETE".into(),
        })
    }

    async fn _bucket_deletion(
        &self,
        bucket: String,
    ) -> Result<Deletion, Error> {
        let client = self.bucket(&bucket).await?;
        let versioned = self._versioned(&bucket).await?;
        let objects = if versioned {
            _versions(&client, &bucket).await?
        } else {
            self._current(&bucket).await?
        };
        let uploads = _uploads(&client, &bucket).await?;
        let confirmation = if versioned {
            format!("DELETE BUCKET {bucket} AND ALL VERSIONS")
        } else {
            format!("DELETE BUCKET {bucket}")
        };
        Ok(Deletion {
            bucket,
            objects,
            uploads,
            remove_bucket: true,
            confirmation,
        })
    }

    // a prefix stands for every object under it
    async fn _keys(
        &self,
        location: Location,
    ) -> Result<Vec<String>, Error> {
        if !location.key.ends_with('/') {
            return Ok(vec![location.key]);
        }
        let objects = self.objects(&location).await?;
        Ok(objects.into_iter().map(|object| object.key).collect())
    }

    async fn _versioned(&self, bucket: &str) -> Result<bool, Error> {
        // R2 doesn't support object versioning
        if self._r2 {
            return Ok(false);
        }
        let output = self
            .bucket(bucket)
            .await?
            .get_bucket_versioning()
            .bucket(bucket)
            .send()
            .await
            .context(VersioningSnafu { bucket })?;
        Ok(output.status().is_some())
    }

    async fn _current(
        &self,
        bucket: &str,
    ) -> Result<Vec<ObjectIdentifier>, Error> {
        let location = Location {
            bucket: bucket.into(),
            key: String::new(),
        };
        self.objects(&location)
            .await?
            .iter()
            .map(|object| _identifier(&object.key, None))
            .collect()
    }
}

async fn _versions(
    client: &Client,
    bucket: &str,
) -> Result<Vec<ObjectIdentifier>, Error> {
    let mut objects = Vec::new();
    let mut key = None;
    let mut version = None;
    loop {
        let output = client
            .list_object_versions()
            .bucket(bucket)
            .set_key_marker(key)
            .set_version_id_marker(version)
            .send()
            .await
            .context(ListVersionsSnafu { bucket })?;
        for entry in output.versions() {
            objects.push(_version(entry)?);
        }
        for marker in output.delete_markers() {
            objects.push(_marker(marker)?);
        }
        if !output.is_truncated().unwrap_or(false) {
            return Ok(objects);
        }
        let marker =
            output.next_key_marker().context(MissingSnafu {
                field: "version pagination marker",
            })?;
        key = Some(marker.into());
        version = output.next_version_id_marker().map(str::to_owned);
    }
}

async fn _uploads(
    client: &Client,
    bucket: &str,
) -> Result<Vec<Upload>, Error> {
    let mut uploads = Vec::new();
    let mut key = None;
    let mut upload = None;
    loop {
        let output = client
            .list_multipart_uploads()
            .bucket(bucket)
            .set_key_marker(key)
            .set_upload_id_marker(upload)
            .send()
            .await
            .context(ListUploadsSnafu { bucket })?;
        for entry in output.uploads() {
            uploads.push(_upload(entry)?);
        }
        if !output.is_truncated().unwrap_or(false) {
            return Ok(uploads);
        }
        let marker =
            output.next_key_marker().context(MissingSnafu {
                field: "upload pagination marker",
            })?;
        key = Some(marker.into());
        upload = output.next_upload_id_marker().map(str::to_owned);
    }
}

fn _line(object: &ObjectIdentifier) -> String {
    let key = tui::escape_control(object.key());
    let version = object
        .version_id()
        .map(|version| format!(" [version {version}]"))
        .unwrap_or_default();
    format!("{key}{version}\n")
}

fn _upload(entry: &MultipartUpload) -> Result<Upload, Error> {
    let key = entry.key().context(MissingSnafu {
        field: "upload key",
    })?;
    let id = entry
        .upload_id()
        .context(MissingSnafu { field: "upload ID" })?;
    Ok(Upload {
        key: key.into(),
        id: id.into(),
    })
}

fn _version(
    entry: &ObjectVersion,
) -> Result<ObjectIdentifier, Error> {
    let key = entry.key().context(MissingSnafu {
        field: "version key",
    })?;
    let version = entry.version_id().context(MissingSnafu {
        field: "version ID",
    })?;
    _identifier(key, Some(version))
}

fn _marker(
    marker: &DeleteMarkerEntry,
) -> Result<ObjectIdentifier, Error> {
    let key = marker.key().context(MissingSnafu {
        field: "delete marker key",
    })?;
    let version = marker.version_id().context(MissingSnafu {
        field: "delete marker version ID",
    })?;
    _identifier(key, Some(version))
}

fn _identifier(
    key: &str,
    version: Option<&str>,
) -> Result<ObjectIdentifier, Error> {
    ObjectIdentifier::builder()
        .key(key)
        .set_version_id(version.map(str::to_owned))
        .build()
        .context(RequestSnafu)
}
