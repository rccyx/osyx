use crate::model::Security;
use qrcode::types::QrError;
use snafu::Snafu;
use std::{io, num::TryFromIntError, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display(
        "can't share {} networks as a personal Wi-Fi QR code",
        security.as_str()
    ))]
    Unshareable { security: Security },

    #[snafu(display("iwd state directory is unavailable"))]
    NoStateDirectory,

    #[snafu(display("can't encode the Wi-Fi QR code"))]
    Encode { source: QrError },

    #[snafu(display("Wi-Fi QR code is too large to draw"))]
    Dimension { source: TryFromIntError },

    #[snafu(display("Wi-Fi QR code is empty"))]
    Empty,

    #[snafu(display(
        "can't open {}, QR sharing needs access to the iwd profile",
        path.display()
    ))]
    Open { path: PathBuf, source: io::Error },

    #[snafu(display("can't read iwd profile {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("iwd profile {} exceeds the size limit", path.display()))]
    Oversized { path: PathBuf },

    #[snafu(display(
        "iwd credentials are encrypted and can't be shared"
    ))]
    Encrypted,

    #[snafu(display("iwd profile has duplicate passphrases"))]
    Duplicate,

    #[snafu(display(
        concat!(
            "iwd has no recoverable Passphrase (a derived PreSharedKey ",
            "can't reveal the original password)",
        )
    ))]
    Unrecoverable,

    #[snafu(display("invalid escape in iwd Passphrase"))]
    Escape,

    #[snafu(display("iwd Passphrase is empty"))]
    Blank,
}
