use crate::profile::{Name, Plaintext};
use privilege::Call;
use serde::{Deserialize, Serialize};

pub use privilege::{Error, authenticate, authenticated};
pub use runtime::{RootAction, serve};
pub use status::Status;

mod privilege;
mod runtime;
pub mod status;
mod wireguard;

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub enum Switch {
    Connected,
    Unchanged,
}

pub fn connect(profile: Plaintext<'_>) -> Result<Switch, Error> {
    privilege::invoke(&Call {
        action: "on",
        name: Some(profile.name),
        input: Some(profile.config),
    })
}

pub fn disconnect() -> Result<Option<String>, Error> {
    privilege::invoke(&Call::bare("off"))
}

pub fn status() -> Result<Status, Error> {
    privilege::invoke(&Call::bare("status"))
}

pub fn ensure_inactive(name: &Name) -> Result<(), Error> {
    privilege::invoke(&Call {
        action: "inactive",
        name: Some(name),
        input: None,
    })
}
