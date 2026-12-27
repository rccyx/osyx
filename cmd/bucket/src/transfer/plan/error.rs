use crate::remote;
use aws_sdk_s3::{
    error::SdkError, operation::head_object::HeadObjectError,
};
use snafu::Snafu;
use std::{io, num::TryFromIntError, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Remote { source: remote::Error },

    #[snafu(display("multiple sources target {target}"))]
    Duplicate { target: String },

    #[snafu(display("nothing to transfer"))]
    Empty,

    #[snafu(display("can't check upload destination {uri}"))]
    Destination {
        uri: String,
        #[snafu(source(from(SdkError<HeadObjectError>, Box::new)))]
        source: Box<SdkError<HeadObjectError>>,
    },

    #[snafu(display("can't read download source {uri}"))]
    Lookup {
        uri: String,
        #[snafu(source(from(SdkError<HeadObjectError>, Box::new)))]
        source: Box<SdkError<HeadObjectError>>,
    },

    #[snafu(display("{uri} has no ETag"))]
    Untagged { uri: String },

    #[snafu(display("{uri} has no size"))]
    Unsized { uri: String },

    #[snafu(display("{uri} has an invalid size"))]
    Size {
        uri: String,
        source: TryFromIntError,
    },

    #[snafu(display("can't check {}", path.display()))]
    Exists { path: PathBuf, source: io::Error },

    #[snafu(display("file/directory collision: {}", path.display()))]
    Kind { path: PathBuf },

    #[snafu(display("can't open download directory {}", path.display()))]
    Root { path: PathBuf, source: io::Error },

    #[snafu(display("object {key} is outside the selected prefix"))]
    Outside { key: String },

    #[snafu(display("invalid local object path: {key:?}"))]
    InvalidKey { key: String },

    #[snafu(display(
        "object key can't be represented safely as a local path: {key:?}"
    ))]
    UnsafeKey { key: String },

    #[snafu(display("parent traversal isn't allowed: {}", path.display()))]
    Traversal { path: PathBuf },

    #[snafu(display("symlink destination: {}", path.display()))]
    Symlink { path: PathBuf },

    #[snafu(display("can't inspect {}", path.display()))]
    Inspect { path: PathBuf, source: io::Error },

    #[snafu(display("open a destination bucket"))]
    NoBucket,

    #[snafu(display(
        "upload destination must be a prefix ending in /"
    ))]
    NotPrefix,

    #[snafu(display("source needs a UTF-8 filename: {}", path.display()))]
    Unnamed { path: PathBuf },

    #[snafu(display("filename isn't UTF-8: {}", path.display()))]
    NonUtf8 { path: PathBuf },

    #[snafu(display("symlink upload isn't supported: {}", path.display()))]
    LinkedSource { path: PathBuf },

    #[snafu(display("not a regular file: {}", path.display()))]
    Irregular { path: PathBuf },

    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },
}
