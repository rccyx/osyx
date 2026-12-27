use super::super::wireguard::Error as WireGuardError;
use crate::{
    INTERFACE,
    profile::{InvalidName, Name, ValidationError},
};
use snafu::Snafu;
use std::{io, num::ParseIntError, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("privileged operation requires root"))]
    NotRoot,

    #[snafu(display("invalid SUDO_UID {value:?}"))]
    SudoUid {
        value: String,
        source: ParseIntError,
    },

    #[snafu(display("can't inspect /run"))]
    Statfs { source: nix::Error },

    #[snafu(display("/run must be tmpfs"))]
    NotTmpfs,

    #[snafu(display("can't create {}", path.display()))]
    Directory { path: PathBuf, source: io::Error },

    #[snafu(display("can't inspect {}", path.display()))]
    Inspect { path: PathBuf, source: io::Error },

    #[snafu(display(
        "{} must be owned by root, private, and not a symlink",
        path.display()
    ))]
    Insecure { path: PathBuf },

    #[snafu(display("can't lock {}", path.display()))]
    Lock { path: PathBuf, source: io::Error },

    #[snafu(display("can't open {}", path.display()))]
    Open { path: PathBuf, source: io::Error },

    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("can't write {}", path.display()))]
    Write { path: PathBuf, source: io::Error },

    #[snafu(display("can't remove {}", path.display()))]
    Remove { path: PathBuf, source: io::Error },

    #[snafu(display("can't move {} to {}", from.display(), to.display()))]
    Move {
        from: PathBuf,
        to: PathBuf,
        source: io::Error,
    },

    #[snafu(display("{} holds an invalid profile name", path.display()))]
    RecordedName { path: PathBuf, source: InvalidName },

    #[snafu(display("invalid profile name"))]
    Name { source: InvalidName },

    #[snafu(display("can't read the profile from stdin"))]
    Stdin { source: io::Error },

    #[snafu(display(
        "profile isn't a usable WireGuard configuration"
    ))]
    Config { source: ValidationError },

    #[snafu(display(
        "unfinished VPN switch in {}; inspect it before retrying",
        base.display()
    ))]
    Unfinished { base: PathBuf },

    #[snafu(display("{INTERFACE} is up but not managed by vpn"))]
    Unmanaged,

    #[snafu(display("disconnect {name} first"))]
    Active { name: Name },

    #[snafu(transparent)]
    WireGuard { source: WireGuardError },

    #[snafu(display("can't encode the reply"))]
    Encode { source: serde_json::Error },

    #[snafu(display("can't send the reply"))]
    Reply { source: io::Error },

    #[snafu(display("can't disconnect the current profile"))]
    Disconnect {
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },

    #[snafu(display(
        "connection failed, so the previous state was restored"
    ))]
    Restored {
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },

    #[snafu(display(
        "connection failed ({failure}) and so did the rollback, inspect {}",
        base.display()
    ))]
    Rollback {
        base: PathBuf,
        failure: Box<Self>,
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },

    #[snafu(display(
        "can't remove {} ({cleanup}) after this failure",
        path.display()
    ))]
    Abandoned {
        path: PathBuf,
        cleanup: io::Error,
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },
}
