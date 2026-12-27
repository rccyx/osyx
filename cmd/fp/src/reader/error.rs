use crate::finger::Finger;
use snafu::Snafu;
use zbus::OwnedObjectPath;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't connect to the system bus"))]
    Connect { source: zbus::Error },

    #[snafu(display("can't reach the fprintd manager"))]
    Manager { source: zbus::Error },

    #[snafu(display("can't discover fprintd readers"))]
    Discover { source: zbus::Error },

    #[snafu(display("can't open fprintd reader {path}"))]
    Device {
        path: OwnedObjectPath,
        source: zbus::Error,
    },

    #[snafu(display("can't read the {property} of reader {path}"))]
    Property {
        property: &'static str,
        path: OwnedObjectPath,
        source: zbus::Error,
    },

    #[snafu(display("can't list enrolled fingers"))]
    List { source: zbus::Error },

    #[snafu(display("fprintd reported an unknown finger {name:?}"))]
    UnknownFinger { name: String },

    #[snafu(display("can't claim the fingerprint reader"))]
    Claim { source: zbus::Error },

    #[snafu(display("can't release the fingerprint reader"))]
    Release { source: zbus::Error },

    #[snafu(display("can't delete the print for {finger}"))]
    Delete { finger: Finger, source: zbus::Error },

    #[snafu(display("can't check enrolled fingers before scanning"))]
    Check {
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },

    #[snafu(display("every selected finger already has a print"))]
    AlreadyEnrolled,

    #[snafu(display("can't enroll {finger}"))]
    Enroll {
        finger: Finger,
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },

    #[snafu(display(
        "{finger} matches a print already saved on the reader, \
         under another finger or another account"
    ))]
    Duplicate { finger: Finger },

    #[snafu(display(
        "the reader has no space for another fingerprint"
    ))]
    Full,

    #[snafu(display("the reader disconnected"))]
    Disconnected,

    #[snafu(display("fprintd reported {status}"))]
    Scan { status: String },

    #[snafu(display("can't subscribe to fprintd {signal} events"))]
    Subscribe {
        signal: &'static str,
        source: zbus::Error,
    },

    #[snafu(display("can't start enrollment"))]
    EnrollStart { source: zbus::Error },

    #[snafu(display("can't stop enrollment"))]
    EnrollStop { source: zbus::Error },

    #[snafu(display("can't start verification"))]
    VerifyStart { source: zbus::Error },

    #[snafu(display("can't stop verification"))]
    VerifyStop { source: zbus::Error },

    #[snafu(display("fprintd stopped sending scan events"))]
    Ended,

    #[snafu(display("can't read an fprintd scan event"))]
    Event { source: zbus::Error },

    // the primary failure stays the source, the cleanup failure rides
    // along so a stuck claim on the reader is still explainable
    #[snafu(display(
        "cleanup also failed ({})",
        ::tui::error_chain(cleanup.as_ref())
    ))]
    Cleanup {
        cleanup: Box<Self>,
        source: Box<Self>,
    },
}
