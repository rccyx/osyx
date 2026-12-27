use snafu::Snafu;
use std::path::PathBuf;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't connect to the system D-Bus"))]
    Connect { source: zbus::Error },

    #[snafu(display("can't open {interface} at {path}"))]
    Proxy {
        interface: &'static str,
        path: String,
        #[snafu(source(from(zbus::Error, Box::new)))]
        source: Box<zbus::Error>,
    },

    #[snafu(display("can't read iwd objects, is iwd running?"))]
    Objects { source: zbus::Error },

    #[snafu(display("can't read iwd daemon info"))]
    Info { source: zbus::Error },

    #[snafu(display(
        "iwd returned a relative state directory {}",
        path.display()
    ))]
    RelativeState { path: PathBuf },

    #[snafu(display("can't read {interface} property {name}"))]
    Get {
        interface: String,
        name: &'static str,
        #[snafu(source(from(zbus::Error, Box::new)))]
        source: Box<zbus::Error>,
    },

    #[snafu(display("D-Bus property {name} is missing"))]
    Missing { name: String },

    #[snafu(display("D-Bus property {name} has the wrong type"))]
    Invalid {
        name: String,
        #[snafu(source(from(zbus::Error, Box::new)))]
        source: Box<zbus::Error>,
    },

    #[snafu(display("D-Bus property {name} isn't an integer"))]
    NotInteger { name: String },

    #[snafu(display(
        "D-Bus property {name} is out of range: {value}"
    ))]
    Range { name: String, value: i128 },
}
