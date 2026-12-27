use super::fixture::{Fixture, ObjectBody};
use crate::transfer::Request;
use std::fs;

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
#[ignore = "requires a local S3 server and BUCKET_TEST_ENDPOINT"]
async fn whole_bucket_download_preserves_root_files_and_nested_directories()
-> Outcome {
    let fixture = Fixture::open().await?;
    let files = [("family.jpg", "photo"), ("notes/day.md", "notes")];
    for (key, text) in files {
        fixture.put(ObjectBody { key, text }).await?;
    }
    fixture
        .put(ObjectBody {
            key: "empty/",
            text: "",
        })
        .await?;
    let destination = fixture.directory.path().join("restore");
    fixture
        .apply(Request::Download {
            sources: vec![fixture.location("")],
            destination: destination.clone(),
        })
        .await?;
    let root = destination.join(&fixture.bucket);
    for (key, text) in files {
        assert_eq!(fs::read_to_string(root.join(key))?, text);
    }
    assert!(root.join("empty").is_dir());
    fixture.clean().await
}

#[tokio::test]
#[ignore = "requires a local S3 server and BUCKET_TEST_ENDPOINT"]
async fn empty_bucket_download_creates_its_local_directory() -> Outcome
{
    let fixture = Fixture::open().await?;
    let destination = fixture.directory.path().join("restore");
    fixture
        .apply(Request::Download {
            sources: vec![fixture.location("")],
            destination: destination.clone(),
        })
        .await?;
    let path = destination.join(&fixture.bucket);
    assert!(path.is_dir());
    assert_eq!(fs::read_dir(path)?.count(), 0);
    fixture.clean().await
}
