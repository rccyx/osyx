use super::fixture::{Fixture, ObjectBody};
use crate::transfer::{
    self, Cancel, Execution, Plan, Progress, Request,
};
use std::{
    error::Error,
    fs::{self, File},
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
};
use tokio::sync::watch;

type Outcome = Result<(), Box<dyn Error>>;

#[tokio::test]
#[ignore = "requires a local S3 server and BUCKET_TEST_ENDPOINT"]
async fn multipart_upload_download_preserves_every_byte() -> Outcome {
    let fixture = Fixture::open().await?;
    let source = fixture.directory.path().join("video.bin");
    let mut file = File::create(&source)?;
    file.set_len(130 * 1024 * 1024)?;
    for offset in [0, 64 * 1024 * 1024, 130 * 1024 * 1024 - 32] {
        file.seek(SeekFrom::Start(offset))?;
        file.write_all(b"multipart-boundary-payload")?;
    }
    drop(file);
    fixture
        .apply(Request::Upload {
            sources: vec![source.clone()],
            destination: fixture.location(""),
        })
        .await?;
    let destination = fixture.directory.path().join("download");
    fixture
        .apply(Request::Download {
            sources: vec![fixture.location("video.bin")],
            destination: destination.clone(),
        })
        .await?;
    _equal(&source, &destination.join("video.bin"))?;
    fixture.clean().await
}

#[tokio::test]
#[ignore = "requires a local S3 server and BUCKET_TEST_ENDPOINT"]
async fn recursive_transfer_preserves_empty_directories() -> Outcome {
    let fixture = Fixture::open().await?;
    let source = fixture.directory.path().join("notes");
    fs::create_dir_all(source.join("empty"))?;
    fs::write(source.join("meeting.txt"), "notes")?;
    fixture
        .apply(Request::Upload {
            sources: vec![source],
            destination: fixture.location("archive/"),
        })
        .await?;
    let destination = fixture.directory.path().join("download");
    fixture
        .apply(Request::Download {
            sources: vec![fixture.location("archive/notes/")],
            destination: destination.clone(),
        })
        .await?;
    assert_eq!(
        fs::read_to_string(destination.join("notes/meeting.txt"))?,
        "notes"
    );
    assert!(destination.join("notes/empty").is_dir());
    fixture.clean().await
}

#[tokio::test]
#[ignore = "requires a local S3 server and BUCKET_TEST_ENDPOINT"]
async fn changed_remote_destination_is_not_overwritten_after_review()
-> Outcome {
    let fixture = Fixture::open().await?;
    fixture
        .put(ObjectBody {
            key: "notes.txt",
            text: "original",
        })
        .await?;
    let source = fixture.directory.path().join("notes.txt");
    fs::write(&source, "replacement")?;
    let plan = Plan::prepare(
        &fixture.remote,
        Request::Upload {
            sources: vec![source],
            destination: fixture.location(""),
        },
    )
    .await?;
    fixture
        .put(ObjectBody {
            key: "notes.txt",
            text: "changed after review",
        })
        .await?;
    let (progress, _receiver) = watch::channel(Progress::default());
    let executed = transfer::execute(
        &fixture.remote,
        Execution {
            plan,
            overwrite: true,
            cancel: Cancel::new(),
            progress,
        },
    )
    .await;
    assert!(executed.is_err());
    let object = fixture
        .remote
        .client
        .get_object()
        .bucket(&fixture.bucket)
        .key("notes.txt")
        .send()
        .await?;
    assert_eq!(
        object.body.collect().await?.into_bytes().as_ref(),
        b"changed after review"
    );
    fixture.clean().await
}

fn _equal(left: &Path, right: &Path) -> Outcome {
    let mut left = File::open(left)?;
    let mut right = File::open(right)?;
    let mut a = vec![0; 64 * 1024];
    let mut b = vec![0; 64 * 1024];
    loop {
        let count = left.read(&mut a)?;
        right.read_exact(
            b.get_mut(..count).ok_or("comparison range")?,
        )?;
        assert_eq!(a.get(..count), b.get(..count));
        if count == 0 {
            assert_eq!(right.read(&mut b)?, 0);
            return Ok(());
        }
    }
}
