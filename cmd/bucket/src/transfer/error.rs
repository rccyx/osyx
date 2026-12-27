use super::{plan, upload};
use crate::remote;
use aws_sdk_s3::{
    error::SdkError,
    operation::{
        get_object::GetObjectError, head_object::HeadObjectError,
    },
};
use snafu::Snafu;
use std::{io, num::TryFromIntError, path::PathBuf};
use tempfile::PersistError;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Remote { source: remote::Error },

    #[snafu(transparent)]
    Plan { source: plan::Error },

    #[snafu(transparent)]
    Upload { source: upload::Error },

    #[snafu(display("transfer cancelled"))]
    Cancelled,

    #[snafu(display("transfer cancelled, last status: {message}"))]
    Interrupted { message: String },

    #[snafu(display(
        "{count} transfer(s) failed:\n{}",
        errors.join("\n")
    ))]
    Failed { count: usize, errors: Vec<String> },

    #[snafu(display("download cancelled"))]
    DownloadCancelled,

    #[snafu(display("download destination {} has no parent", path.display()))]
    Parentless { path: PathBuf },

    #[snafu(display("can't create {}", path.display()))]
    Directory { path: PathBuf, source: io::Error },

    #[snafu(display("can't create a temporary file in {}", path.display()))]
    Temporary { path: PathBuf, source: io::Error },

    #[snafu(display("can't save {}", path.display()))]
    Persist { path: PathBuf, source: PersistError },

    #[snafu(display("can't read {uri} before downloading"))]
    Head {
        uri: String,
        #[snafu(source(from(SdkError<HeadObjectError>, Box::new)))]
        source: Box<SdkError<HeadObjectError>>,
    },

    #[snafu(display("{uri} has no size"))]
    Unsized { uri: String },

    #[snafu(display("{uri} has an invalid size"))]
    Size {
        uri: String,
        source: TryFromIntError,
    },

    #[snafu(display("{uri} has no ETag"))]
    Untagged { uri: String },

    #[snafu(display(
        "{uri} changed after review, prepare the download again"
    ))]
    Changed { uri: String },

    #[snafu(display("can't download a range of {uri}"))]
    Range {
        uri: String,
        #[snafu(source(from(SdkError<GetObjectError>, Box::new)))]
        source: Box<SdkError<GetObjectError>>,
    },

    #[snafu(display(
        "server didn't honor the download range for {uri}"
    ))]
    Unranged { uri: String },

    #[snafu(display("can't read the download body of {uri}"))]
    Body { uri: String, source: io::Error },

    #[snafu(display(
        "the read returned more bytes than the buffer holds"
    ))]
    Buffer,

    #[snafu(display("server returned too many bytes for {uri}"))]
    Overrun { uri: String },

    #[snafu(display("download range of {uri} ended early"))]
    Short { uri: String },

    #[snafu(display("can't write {}", path.display()))]
    Write { path: PathBuf, source: io::Error },

    #[snafu(display("download size of {} doesn't match", path.display()))]
    Mismatch { path: PathBuf },
}
