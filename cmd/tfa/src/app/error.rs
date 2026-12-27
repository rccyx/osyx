use crate::otp;
use gpg_store::StoreError;
use snafu::Snafu;
use std::str::Utf8Error;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Store { source: StoreError },

    #[snafu(transparent)]
    Otp { source: otp::Error },

    #[snafu(display(
        "can't find the data directory, set XDG_DATA_HOME or HOME \
         to an absolute path"
    ))]
    Location,

    #[snafu(display("stored secret is too large"))]
    TooLarge,

    #[snafu(display("stored secret isn't UTF-8"))]
    Encoding { source: Utf8Error },
}
