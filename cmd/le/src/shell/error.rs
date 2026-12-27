use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't write the exports"))]
    Write { source: io::Error },

    #[snafu(display("can't encode the exports as JSON"))]
    Json { source: serde_json::Error },
}
