use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display(
        "can't run smartctl, it comes with smartmontools"
    ))]
    Spawn { source: io::Error },

    #[snafu(display("smartctl was stopped by a signal"))]
    Signal,

    #[snafu(display("smartctl printed nothing: {stderr}"))]
    Silent { stderr: String },

    #[snafu(display(
        "smartctl printed output that isn't valid JSON"
    ))]
    Json { source: serde_json::Error },

    #[snafu(display("smartctl rejected its arguments: {reason}"))]
    Usage { reason: String },

    #[snafu(display("smartctl couldn't open the drive: {reason}"))]
    Open { reason: String },
}
