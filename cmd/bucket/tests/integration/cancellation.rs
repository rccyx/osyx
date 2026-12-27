use super::fixture::Fixture;
use crate::transfer::{
    self, Cancel, Execution, Plan, Progress, Request,
};
use std::{fs::File, time::Duration};
use tokio::sync::watch;

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
#[ignore = "requires a local S3 server and BUCKET_TEST_ENDPOINT"]
async fn cancelling_active_upload_aborts_unfinished_parts() -> Outcome
{
    let fixture = Fixture::open().await?;
    let source = fixture.directory.path().join("large-video.bin");
    File::create(&source)?.set_len(512 * 1024 * 1024)?;
    let plan = Plan::prepare(
        &fixture.remote,
        Request::Upload {
            sources: vec![source],
            destination: fixture.location(""),
        },
    )
    .await?;
    let cancel = Cancel::new();
    let stop = cancel.clone();
    let remote = fixture.remote.clone();
    let (progress, mut receiver) =
        watch::channel(Progress::default());
    let task = tokio::spawn(async move {
        transfer::execute(
            &remote,
            Execution {
                plan,
                overwrite: false,
                cancel: stop,
                progress,
            },
        )
        .await
    });
    // the borrow guard has to drop right here or the upload can't report
    tokio::time::timeout(
        Duration::from_secs(30),
        receiver.wait_for(|progress| progress.bytes > 0),
    )
    .await
    .map_err(|_| "upload didn't report a completed part")??;
    cancel.stop();
    assert!(
        task.await?.is_err(),
        "cancelled upload unexpectedly completed"
    );
    assert!(
        fixture
            .remote
            .objects(&fixture.location(""))
            .await?
            .is_empty()
    );
    let uploads = fixture
        .remote
        .client
        .list_multipart_uploads()
        .bucket(&fixture.bucket)
        .send()
        .await?;
    assert!(uploads.uploads().is_empty());
    fixture.clean().await
}
