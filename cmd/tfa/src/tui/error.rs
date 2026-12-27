use crate::{app, clipboard, otp};
use gpg_store::{InvalidName, KeysError};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Session { source: ::tui::Error },

    #[snafu(transparent)]
    App { source: app::Error },

    #[snafu(transparent)]
    Otp { source: otp::Error },

    #[snafu(transparent)]
    Clipboard { source: clipboard::Error },

    #[snafu(display("can't read terminal input"))]
    Poll { source: io::Error },

    #[snafu(display("invalid account name"))]
    Name { source: InvalidName },

    #[snafu(display("can't list GPG secret keys"))]
    Keys { source: KeysError },

    #[snafu(display(
        "no GPG secret keys found, create or import an encryption \
         key with gpg first"
    ))]
    NoKeys,

    #[snafu(display("unlock an account first"))]
    Locked,
}
