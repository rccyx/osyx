use hmac::digest::InvalidLength;
use snafu::Snafu;
use std::time::SystemTimeError;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("system clock is before 1970"))]
    Clock { source: SystemTimeError },

    #[snafu(display(
        "enter a Base32 secret of at most 4096 characters"
    ))]
    Length,

    #[snafu(display("invalid Base32 secret"))]
    Base32,

    #[snafu(display("empty decoded secret"))]
    Empty,

    #[snafu(display("the secret isn't a usable HMAC key"))]
    Key { source: InvalidLength },

    #[snafu(display("the HMAC digest is too short to truncate"))]
    Digest,
}
