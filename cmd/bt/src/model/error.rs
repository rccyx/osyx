use snafu::Snafu;
use std::error::Error as StdError;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("no Bluetooth adapter found"))]
    NoAdapter,

    #[snafu(display("Bluetooth adapter not found: {selector}"))]
    UnknownAdapter { selector: String },

    #[snafu(display("device not found: {selector}"))]
    UnknownDevice { selector: String },

    #[snafu(display(
        "ambiguous device name, use its Bluetooth address"
    ))]
    Ambiguous,

    #[snafu(display("device has disappeared or changed identity"))]
    Vanished,

    #[snafu(display("invalid adapter path {path}"))]
    AdapterPath { path: String },

    #[snafu(display("missing BlueZ property {name}"))]
    Missing { name: String },

    #[snafu(display("can't copy BlueZ property {name}"))]
    Copy { name: String, source: zbus::Error },

    #[snafu(display("invalid BlueZ property {name}"))]
    Invalid {
        name: String,
        source: Box<dyn StdError + Send + Sync>,
    },
}
