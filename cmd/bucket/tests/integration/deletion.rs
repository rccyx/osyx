use super::fixture::{Fixture, ObjectBody};
use crate::remote::Target;
use aws_sdk_s3::types::{
    BucketVersioningStatus, VersioningConfiguration,
};

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
#[ignore = "requires a local S3 server and BUCKET_TEST_ENDPOINT"]
async fn bucket_deletion_includes_versions_and_delete_markers()
-> Outcome {
    let fixture = Fixture::open().await?;
    fixture
        .remote
        .client
        .put_bucket_versioning()
        .bucket(&fixture.bucket)
        .versioning_configuration(
            VersioningConfiguration::builder()
                .status(BucketVersioningStatus::Enabled)
                .build(),
        )
        .send()
        .await?;
    for text in ["first", "second"] {
        fixture
            .put(ObjectBody {
                key: "photo.jpg",
                text,
            })
            .await?;
    }
    fixture
        .remote
        .client
        .delete_object()
        .bucket(&fixture.bucket)
        .key("photo.jpg")
        .send()
        .await?;
    let plan = fixture
        .remote
        .plan_delete(Target::Bucket(fixture.bucket.clone()))
        .await?;
    assert_eq!(plan.objects.len(), 3);
    assert!(plan.confirmation.ends_with("AND ALL VERSIONS"));
    fixture.remote.delete(&plan).await?;
    assert!(
        fixture
            .remote
            .client
            .head_bucket()
            .bucket(&fixture.bucket)
            .send()
            .await
            .is_err()
    );
    Ok(())
}

#[tokio::test]
#[ignore = "requires a local S3 server and BUCKET_TEST_ENDPOINT"]
async fn deletion_review_expands_more_than_one_object_page() -> Outcome
{
    let fixture = Fixture::open().await?;
    for index in 0..1003 {
        fixture
            .put(ObjectBody {
                key: &format!("folder/{index}"),
                text: "entry",
            })
            .await?;
    }
    let plan = fixture
        .remote
        .plan_delete(Target::Objects(vec![
            fixture.location("folder/"),
        ]))
        .await?;
    assert_eq!(plan.objects.len(), 1003);
    fixture.remote.delete(&plan).await?;
    assert!(
        fixture
            .remote
            .objects(&fixture.location(""))
            .await?
            .is_empty()
    );
    fixture.clean().await
}
