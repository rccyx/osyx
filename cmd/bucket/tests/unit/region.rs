use super::Remote;
use crate::remote::{Connection, Endpoint};
use aws_sdk_s3::{
    Client,
    config::{Credentials, Region},
    types::Bucket,
};
use std::{fs, process::Command};

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
async fn bucket_listing_regions_route_requests_without_changing_the_default()
-> Outcome {
    let remote = _remote(None);
    for (name, region) in
        [("photos", "eu-west-1"), ("notes", "ap-southeast-2")]
    {
        remote
            .remember_region(
                &Bucket::builder()
                    .name(name)
                    .bucket_region(region)
                    .build(),
            )
            .await;
        let client = remote.bucket(name).await?;
        assert_eq!(
            client.config().region().map(Region::as_ref),
            Some(region)
        );
    }
    assert_eq!(
        remote.client.config().region().map(Region::as_ref),
        Some("us-east-1")
    );
    Ok(())
}

#[tokio::test]
async fn custom_endpoint_is_preserved_instead_of_using_aws_bucket_regions()
-> Outcome {
    let remote = _remote(Some("http://127.0.0.1:9000"));
    remote
        .remember_region(
            &Bucket::builder()
                .name("photos")
                .bucket_region("eu-west-1")
                .build(),
        )
        .await;
    let client = remote.bucket("photos").await?;
    assert_eq!(
        client.config().region().map(Region::as_ref),
        Some("us-east-1")
    );
    Ok(())
}

// the profile loader reads process-wide env, so the real check runs in a
// child process with a private AWS config
#[tokio::test]
async fn named_profile_uses_its_own_region() -> Outcome {
    if std::env::var_os("BUCKET_PROFILE_TEST").is_some() {
        let remote = Remote::connect(Connection {
            profile: Some("personal".into()),
            region: None,
            endpoint: None,
        })
        .await;
        assert_eq!(
            remote.client.config().region().map(Region::as_ref),
            Some("eu-west-1")
        );
        return Ok(());
    }
    let directory = tempfile::tempdir()?;
    let config = directory.path().join("config");
    let credentials = directory.path().join("credentials");
    fs::write(
        &config,
        "[default]\nregion=us-east-1\n\
         [profile personal]\nregion=eu-west-1\n",
    )?;
    fs::write(
        &credentials,
        "[personal]\naws_access_key_id=local-test\n\
         aws_secret_access_key=local-test\n",
    )?;
    let mut command = Command::new(std::env::current_exe()?);
    for name in [
        "AWS_REGION",
        "AWS_DEFAULT_REGION",
        "AWS_PROFILE",
        "AWS_DEFAULT_PROFILE",
        "AWS_ENDPOINT_URL",
        "AWS_ENDPOINT_URL_S3",
    ] {
        command.env_remove(name);
    }
    let output = command
        .args([
            "--exact",
            "remote::region::tests::named_profile_uses_its_own_region",
            "--nocapture",
        ])
        .env("BUCKET_PROFILE_TEST", "1")
        .env("AWS_CONFIG_FILE", config)
        .env("AWS_SHARED_CREDENTIALS_FILE", credentials)
        .env("AWS_EC2_METADATA_DISABLED", "true")
        .output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // an exact filter that matches nothing still exits 0
    assert!(stdout.contains("1 passed"), "{stdout}");
    Ok(())
}

fn _remote(endpoint: Option<&str>) -> Remote {
    let mut builder = aws_sdk_s3::config::Builder::new()
        .behavior_version_latest()
        .region(Region::new("us-east-1"))
        .credentials_provider(Credentials::new(
            "local-test",
            "local-test",
            None,
            None,
            "test",
        ));
    builder.set_endpoint_url(endpoint.map(str::to_owned));
    Remote::new(
        Client::from_conf(builder.build()),
        Endpoint {
            label: "test".into(),
            url: endpoint.map(str::to_owned),
        },
    )
}
