use snafu::Snafu;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("authentication request expired"))]
    Expired,

    #[snafu(display("input contains control characters"))]
    Control,

    #[snafu(display("input exceeds {limit} bytes"))]
    Oversized { limit: usize },

    #[snafu(display("name is required"))]
    NameRequired,

    #[snafu(display("password is required"))]
    PasswordRequired,
}
