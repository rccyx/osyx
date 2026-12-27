use super::{
    Entry, Error, Location, Page, Remote,
    error::{
        AccessSnafu, BlockPublicAccessSnafu, CheckBucketSnafu,
        CreateBucketSnafu, CreateFolderSnafu, EmptyNameSnafu,
        ExistsSnafu, FolderNameSnafu, ListBucketsSnafu, MissingSnafu,
        NoRegionSnafu,
    },
};
use aws_sdk_s3::{
    error::{ProvideErrorMetadata, SdkError},
    operation::{
        get_public_access_block::GetPublicAccessBlockError,
        head_bucket::HeadBucketError,
    },
    types::{
        BucketLocationConstraint, CreateBucketConfiguration,
        PublicAccessBlockConfiguration,
    },
};
use snafu::{OptionExt, ResultExt, ensure};

impl Remote {
    pub async fn bucket_page(
        &self,
        token: Option<String>,
    ) -> Result<Page, Error> {
        let output = self
            .client
            .list_buckets()
            .set_continuation_token(token)
            .max_buckets(1000)
            .send()
            .await
            .context(ListBucketsSnafu)?;
        let mut entries = Vec::new();
        for bucket in output.buckets() {
            self.remember_region(bucket).await;
            let name = bucket.name().context(MissingSnafu {
                field: "bucket name",
            })?;
            entries.push(Entry {
                name: name.into(),
                key: name.into(),
                directory: true,
                size: 0,
                etag: None,
                modified: bucket
                    .creation_date()
                    .map(ToString::to_string)
                    .unwrap_or_default(),
            });
        }
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(Page {
            entries,
            next: output.continuation_token().map(str::to_owned),
        })
    }

    pub async fn create_bucket(
        &self,
        name: &str,
    ) -> Result<(), Error> {
        ensure!(!name.is_empty(), EmptyNameSnafu);
        self._absent(name).await?;
        let region =
            self.client.config().region().context(NoRegionSnafu)?;
        let mut request = self.client.create_bucket().bucket(name);
        // us-east-1 rejects an explicit location constraint and R2 has none
        if !self._r2 && region.as_ref() != "us-east-1" {
            request = request.create_bucket_configuration(
                CreateBucketConfiguration::builder()
                    .location_constraint(
                        BucketLocationConstraint::from(
                            region.as_ref(),
                        ),
                    )
                    .build(),
            );
        }
        request.send().await.context(CreateBucketSnafu { name })?;
        if self._r2 {
            return Ok(());
        }
        self.client
            .put_public_access_block()
            .bucket(name)
            .public_access_block_configuration(_blocked())
            .send()
            .await
            .context(BlockPublicAccessSnafu { name })?;
        Ok(())
    }

    // S3 answers NoSuchPublicAccessBlockConfiguration for a bucket that
    // never set the block, so that reads as not configured
    pub async fn access(&self, name: &str) -> Result<String, Error> {
        if self._r2 {
            return Ok("R2: public domain access is managed in \
                       Cloudflare and isn't available through the S3 API"
                .into());
        }
        let fetched = self
            .bucket(name)
            .await?
            .get_public_access_block()
            .bucket(name)
            .send()
            .await;
        match fetched {
            Ok(output) => Ok(_settings(
                output.public_access_block_configuration(),
            )),
            Err(error) if _unconfigured(&error) => {
                Ok(_settings(None))
            }
            Err(error) => Err(error).context(AccessSnafu { name }),
        }
    }

    pub async fn mkdir(
        &self,
        location: &Location,
    ) -> Result<(), Error> {
        ensure!(!location.key.is_empty(), FolderNameSnafu);
        let key = format!("{}/", location.key.trim_end_matches('/'));
        self.bucket(&location.bucket)
            .await?
            .put_object()
            .bucket(&location.bucket)
            .key(key)
            .if_none_match("*")
            .send()
            .await
            .with_context(|_| CreateFolderSnafu {
                uri: location.uri(),
            })?;
        Ok(())
    }

    async fn _absent(&self, name: &str) -> Result<(), Error> {
        match self.client.head_bucket().bucket(name).send().await {
            Ok(_) => ExistsSnafu { name }.fail(),
            Err(error)
                if error
                    .as_service_error()
                    .is_some_and(HeadBucketError::is_not_found) =>
            {
                Ok(())
            }
            Err(error) => {
                Err(error).context(CheckBucketSnafu { name })
            }
        }
    }
}

fn _blocked() -> PublicAccessBlockConfiguration {
    PublicAccessBlockConfiguration::builder()
        .block_public_acls(true)
        .ignore_public_acls(true)
        .block_public_policy(true)
        .restrict_public_buckets(true)
        .build()
}

fn _settings(
    block: Option<&PublicAccessBlockConfiguration>,
) -> String {
    let Some(block) = block else {
        return "Block Public Access: not configured".into();
    };
    format!(
        "Block Public Access\n\
         Block public ACLs: {}\n\
         Ignore public ACLs: {}\n\
         Block public policy: {}\n\
         Restrict public buckets: {}",
        _flag(block.block_public_acls()),
        _flag(block.ignore_public_acls()),
        _flag(block.block_public_policy()),
        _flag(block.restrict_public_buckets())
    )
}

const fn _flag(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "on",
        Some(false) => "off",
        None => "unset",
    }
}

fn _unconfigured(
    error: &SdkError<GetPublicAccessBlockError>,
) -> bool {
    error
        .as_service_error()
        .and_then(ProvideErrorMetadata::code)
        == Some("NoSuchPublicAccessBlockConfiguration")
}
