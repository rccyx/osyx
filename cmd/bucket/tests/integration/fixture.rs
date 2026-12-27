use crate::{
    remote::{Endpoint, Location, Remote, Target},
    transfer::{self, Cancel, Execution, Plan, Progress, Request},
};
use aws_sdk_s3::{
    Client,
    config::{Credentials, Region},
    primitives::ByteStream,
};
use std::error::Error;
use tokio::sync::watch;

pub(super) struct Fixture {
    pub(super) remote: Remote,
    pub(super) bucket: String,
    pub(super) directory: tempfile::TempDir,
}

pub(super) struct ObjectBody<'a> {
    pub key: &'a str,
    pub text: &'a str,
}

impl Fixture {
    pub(super) async fn open() -> Result<Self, Box<dyn Error>> {
        let endpoint = std::env::var("BUCKET_TEST_ENDPOINT")
            .map_err(|_| "set BUCKET_TEST_ENDPOINT")?;
        if !endpoint.starts_with("http://127.0.0.1:") {
            return Err(
                "storage tests require a localhost endpoint".into()
            );
        }
        let directory = tempfile::tempdir()?;
        let name = directory
            .path()
            .file_name()
            .ok_or("test directory has no name")?
            .to_string_lossy()
            .trim_start_matches('.')
            .to_lowercase();
        let bucket = format!("bucket-test-{name}");
        let client = Client::from_conf(
            aws_sdk_s3::config::Builder::new()
                .behavior_version_latest()
                .region(Region::new("us-east-1"))
                .endpoint_url(&endpoint)
                .force_path_style(true)
                .credentials_provider(Credentials::new(
                    "bucket-test",
                    "bucket-test-local-only",
                    None,
                    None,
                    "local-test",
                ))
                .build(),
        );
        client.create_bucket().bucket(&bucket).send().await?;
        Ok(Self {
            remote: Remote::new(
                client,
                Endpoint {
                    label: "local S3 test".into(),
                    url: Some(endpoint),
                },
            ),
            bucket,
            directory,
        })
    }

    pub(super) fn location(&self, key: &str) -> Location {
        Location {
            bucket: self.bucket.clone(),
            key: key.into(),
        }
    }

    pub(super) async fn apply(
        &self,
        request: Request,
    ) -> Result<(), Box<dyn Error>> {
        let plan = Plan::prepare(&self.remote, request).await?;
        let (progress, _receiver) =
            watch::channel(Progress::default());
        transfer::execute(
            &self.remote,
            Execution {
                plan,
                overwrite: false,
                cancel: Cancel::new(),
                progress,
            },
        )
        .await?;
        Ok(())
    }

    pub(super) async fn put(
        &self,
        body: ObjectBody<'_>,
    ) -> Result<(), Box<dyn Error>> {
        let ObjectBody { key, text } = body;
        self.remote
            .client
            .put_object()
            .bucket(&self.bucket)
            .key(key)
            .body(ByteStream::from(text.as_bytes().to_vec()))
            .send()
            .await?;
        Ok(())
    }

    pub(super) async fn clean(self) -> Result<(), Box<dyn Error>> {
        let plan = self
            .remote
            .plan_delete(Target::Bucket(self.bucket))
            .await?;
        self.remote.delete(&plan).await?;
        Ok(())
    }
}
