use crate::remote;
use aws_sdk_s3::{
    error::{DisplayErrorContext, SdkError},
    operation::{
        abort_multipart_upload::AbortMultipartUploadError,
        complete_multipart_upload::CompleteMultipartUploadError,
        create_multipart_upload::CreateMultipartUploadError,
        put_object::PutObjectError, upload_part::UploadPartError,
    },
    primitives::ByteStreamError,
};
use snafu::Snafu;
use std::{io, path::PathBuf};
use tokio::task::JoinError;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Remote { source: remote::Error },

    #[snafu(display("upload cancelled"))]
    Cancelled,

    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("{} changed size after review", path.display()))]
    Resized { path: PathBuf },

    #[snafu(display("{} changed while reading", path.display()))]
    Changed { path: PathBuf },

    #[snafu(display(
        "{} changed during upload, uploaded parts discarded",
        path.display()
    ))]
    Moved { path: PathBuf },

    #[snafu(display(
        "{bytes}-byte file exceeds multipart upload capacity"
    ))]
    Capacity { bytes: u64 },

    #[snafu(display("can't upload {uri}"))]
    Put {
        uri: String,
        #[snafu(source(from(SdkError<PutObjectError>, Box::new)))]
        source: Box<SdkError<PutObjectError>>,
    },

    #[snafu(display("can't start the multipart upload of {uri}"))]
    Start {
        uri: String,
        #[snafu(source(from(
            SdkError<CreateMultipartUploadError>,
            Box::new
        )))]
        source: Box<SdkError<CreateMultipartUploadError>>,
    },

    #[snafu(display("multipart upload of {uri} has no upload ID"))]
    Unidentified { uri: String },

    #[snafu(display("a part upload worker stopped"))]
    Worker { source: JoinError },

    #[snafu(display("can't read part {number} of {}", path.display()))]
    Body {
        number: i32,
        path: PathBuf,
        source: ByteStreamError,
    },

    #[snafu(display("can't upload part {number}"))]
    Part {
        number: i32,
        #[snafu(source(from(SdkError<UploadPartError>, Box::new)))]
        source: Box<SdkError<UploadPartError>>,
    },

    #[snafu(display("uploaded part {number} has no ETag"))]
    Untagged { number: i32 },

    #[snafu(display("can't complete the multipart upload of {uri}"))]
    Complete {
        uri: String,
        #[snafu(source(from(
            SdkError<CompleteMultipartUploadError>,
            Box::new
        )))]
        source: Box<SdkError<CompleteMultipartUploadError>>,
    },

    // the upload failure stays the source so the abort failure can't
    // replace it
    #[snafu(display(
        "abort failed, unfinished upload {id} may remain ({})",
        DisplayErrorContext(cleanup.as_ref())
    ))]
    Abandoned {
        id: String,
        cleanup: Box<SdkError<AbortMultipartUploadError>>,
        // snafu reads Self here as the context selector
        #[expect(clippy::use_self, reason = "snafu attribute")]
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Error>,
    },
}
