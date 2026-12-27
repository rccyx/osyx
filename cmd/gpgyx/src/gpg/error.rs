use super::Cause;
use snafu::Snafu;
use std::{io, process::ExitStatus};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("cancelled"))]
    Cancelled,

    #[snafu(display("can't open the GnuPG status file"))]
    Records { source: io::Error },

    #[snafu(display("can't open the GnuPG diagnostics file"))]
    Diagnostics { source: io::Error },

    #[snafu(display("can't open a scratch file for GnuPG output"))]
    Scratch { source: io::Error },

    #[snafu(display("can't launch GnuPG"))]
    Spawn { source: io::Error },

    #[snafu(display("can't wait for GnuPG"))]
    Wait { source: io::Error },

    #[snafu(display("can't read GnuPG output"))]
    Read { source: io::Error },

    #[snafu(display("the GnuPG input thread panicked"))]
    Writer,

    #[snafu(display(
        "can't stream input to GnuPG{}",
        _reported(gpg.as_deref())
    ))]
    Streamed {
        source: Cause,
        gpg: Option<Box<Self>>,
    },

    #[snafu(display("GnuPG failed ({exit})\n{diagnostics}"))]
    Failed {
        exit: ExitStatus,
        diagnostics: String,
    },

    #[snafu(display("missing private key {key}\n{diagnostics}"))]
    MissingKey { key: String, diagnostics: String },

    #[snafu(display("input isn't an encrypted OpenPGP message"))]
    Plaintext,

    #[snafu(display("no encrypted OpenPGP message found"))]
    Unencrypted,

    #[snafu(display("no valid OpenPGP signature found"))]
    Unsigned,

    #[snafu(transparent)]
    Fingerprint {
        source: gpg_store::InvalidFingerprint,
    },

    #[snafu(display("key {fingerprint} is unavailable"))]
    Unavailable { fingerprint: String },

    #[snafu(display("key {fingerprint} can't encrypt"))]
    Encryption { fingerprint: String },

    #[snafu(display(
        "private key {fingerprint} isn't available locally"
    ))]
    Local { fingerprint: String },

    #[snafu(display("signing key {fingerprint} is unavailable"))]
    Signing { fingerprint: String },
}

// a broken pipe from the writer usually means GnuPG quit first, so its
// own failure rides along in the message
fn _reported(gpg: Option<&Error>) -> String {
    gpg.map_or_else(String::new, |error| {
        format!(", GnuPG reported: {error}")
    })
}
