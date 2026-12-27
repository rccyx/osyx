use aws_sdk_s3::{
    error::{BuildError, SdkError},
    operation::{
        abort_multipart_upload::AbortMultipartUploadError,
        create_bucket::CreateBucketError,
        delete_bucket::DeleteBucketError,
        delete_objects::DeleteObjectsError,
        get_bucket_versioning::GetBucketVersioningError,
        get_public_access_block::GetPublicAccessBlockError,
        head_bucket::HeadBucketError, head_object::HeadObjectError,
        list_buckets::ListBucketsError,
        list_multipart_uploads::ListMultipartUploadsError,
        list_object_versions::ListObjectVersionsError,
        list_objects_v2::ListObjectsV2Error,
        put_object::PutObjectError,
        put_public_access_block::PutPublicAccessBlockError,
    },
    types::Error as ObjectError,
};
use snafu::Snafu;
use std::num::TryFromIntError;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("specify a bucket: s3://BUCKET/KEY"))]
    MissingBucket,

    #[snafu(display("{field} missing from the response"))]
    Missing { field: &'static str },

    #[snafu(display("object {key} has an invalid size"))]
    Size {
        key: String,
        source: TryFromIntError,
    },

    #[snafu(display("can't list buckets"))]
    ListBuckets {
        #[snafu(source(from(SdkError<ListBucketsError>, Box::new)))]
        source: Box<SdkError<ListBucketsError>>,
    },

    #[snafu(display("can't list {uri}"))]
    ListObjects {
        uri: String,
        #[snafu(source(from(SdkError<ListObjectsV2Error>, Box::new)))]
        source: Box<SdkError<ListObjectsV2Error>>,
    },

    #[snafu(display("can't expand prefix {uri}"))]
    Expand {
        uri: String,
        #[snafu(source(from(SdkError<ListObjectsV2Error>, Box::new)))]
        source: Box<SdkError<ListObjectsV2Error>>,
    },

    #[snafu(display("can't read the details of {uri}"))]
    Details {
        uri: String,
        #[snafu(source(from(SdkError<HeadObjectError>, Box::new)))]
        source: Box<SdkError<HeadObjectError>>,
    },

    #[snafu(display("can't discover the region of bucket {name}"))]
    Region {
        name: String,
        #[snafu(source(from(SdkError<HeadBucketError>, Box::new)))]
        source: Box<SdkError<HeadBucketError>>,
    },

    #[snafu(display("bucket name is empty"))]
    EmptyName,

    #[snafu(display("bucket already exists: {name}"))]
    Exists { name: String },

    #[snafu(display("can't check bucket {name} before creating it"))]
    CheckBucket {
        name: String,
        #[snafu(source(from(SdkError<HeadBucketError>, Box::new)))]
        source: Box<SdkError<HeadBucketError>>,
    },

    #[snafu(display("region isn't configured"))]
    NoRegion,

    #[snafu(display("can't create bucket {name}"))]
    CreateBucket {
        name: String,
        #[snafu(source(from(SdkError<CreateBucketError>, Box::new)))]
        source: Box<SdkError<CreateBucketError>>,
    },

    #[snafu(display(
        "bucket {name} was created but Block Public Access couldn't be set"
    ))]
    BlockPublicAccess {
        name: String,
        #[snafu(source(from(
            SdkError<PutPublicAccessBlockError>,
            Box::new
        )))]
        source: Box<SdkError<PutPublicAccessBlockError>>,
    },

    #[snafu(display(
        "can't read the public access settings of {name}"
    ))]
    Access {
        name: String,
        #[snafu(source(from(
            SdkError<GetPublicAccessBlockError>,
            Box::new
        )))]
        source: Box<SdkError<GetPublicAccessBlockError>>,
    },

    #[snafu(display("specify a folder name"))]
    FolderName,

    #[snafu(display("can't create folder {uri}"))]
    CreateFolder {
        uri: String,
        #[snafu(source(from(SdkError<PutObjectError>, Box::new)))]
        source: Box<SdkError<PutObjectError>>,
    },

    #[snafu(display("nothing selected"))]
    NothingSelected,

    #[snafu(display("select objects from one bucket"))]
    MixedBuckets,

    #[snafu(display("use bucket delete to remove a bucket"))]
    BucketKey,

    #[snafu(display("can't build the deletion request"))]
    Request { source: BuildError },

    #[snafu(display(
        "can't check versioning on {bucket} before deletion"
    ))]
    Versioning {
        bucket: String,
        #[snafu(source(from(
            SdkError<GetBucketVersioningError>,
            Box::new
        )))]
        source: Box<SdkError<GetBucketVersioningError>>,
    },

    #[snafu(display(
        "can't list object versions and delete markers in {bucket}"
    ))]
    ListVersions {
        bucket: String,
        #[snafu(source(from(SdkError<ListObjectVersionsError>, Box::new)))]
        source: Box<SdkError<ListObjectVersionsError>>,
    },

    #[snafu(display("can't list unfinished uploads in {bucket}"))]
    ListUploads {
        bucket: String,
        #[snafu(source(from(
            SdkError<ListMultipartUploadsError>,
            Box::new
        )))]
        source: Box<SdkError<ListMultipartUploadsError>>,
    },

    #[snafu(display("can't delete objects from {bucket}"))]
    DeleteObjects {
        bucket: String,
        #[snafu(source(from(SdkError<DeleteObjectsError>, Box::new)))]
        source: Box<SdkError<DeleteObjectsError>>,
    },

    #[snafu(display(
        "{} objects couldn't be deleted from {bucket}: {}",
        errors.len(),
        _refusals(errors)
    ))]
    Undeleted {
        bucket: String,
        errors: Vec<ObjectError>,
    },

    #[snafu(display("can't abort the unfinished upload of {key}"))]
    AbortUpload {
        key: String,
        #[snafu(source(from(
            SdkError<AbortMultipartUploadError>,
            Box::new
        )))]
        source: Box<SdkError<AbortMultipartUploadError>>,
    },

    #[snafu(display(
        "can't delete bucket {bucket}, new objects or retained \
         versions may still exist"
    ))]
    DeleteBucket {
        bucket: String,
        #[snafu(source(from(SdkError<DeleteBucketError>, Box::new)))]
        source: Box<SdkError<DeleteBucketError>>,
    },
}

fn _refusals(errors: &[ObjectError]) -> String {
    errors
        .iter()
        .map(|error| {
            format!(
                "{} ({}: {})",
                tui::escape_control(error.key().unwrap_or("unnamed")),
                error.code().unwrap_or("no code"),
                error.message().unwrap_or("no message")
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}
