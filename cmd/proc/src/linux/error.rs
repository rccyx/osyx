use crate::Action;
use rustix::io::Errno;
use snafu::Snafu;
use std::{
    io,
    num::{ParseIntError, TryFromIntError},
    path::PathBuf,
};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't list {}", path.display()))]
    List { path: PathBuf, source: io::Error },

    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },

    #[snafu(display("can't parse {}", path.display()))]
    Parse {
        path: PathBuf,
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },

    #[snafu(display("missing {field}"))]
    Missing { field: &'static str },

    #[snafu(display("incomplete {field}"))]
    Incomplete { field: &'static str },

    #[snafu(display("invalid {field}"))]
    Invalid {
        field: &'static str,
        source: ParseIntError,
    },

    #[snafu(display("{field} is out of range"))]
    Range {
        field: &'static str,
        source: TryFromIntError,
    },

    #[snafu(display("{field} is zero"))]
    Zero { field: &'static str },

    #[snafu(display("missing stat field {index}"))]
    Field { index: usize },

    #[snafu(display("invalid stat field {index}"))]
    Counter { index: usize, source: ParseIntError },

    #[snafu(display("process {pid} disappeared"))]
    Vanished { pid: u32, source: io::Error },

    #[snafu(display(
        "process {pid} was replaced by another process"
    ))]
    Replaced { pid: u32 },

    #[snafu(display(
        "won't signal PID {pid}, it's init or proc itself"
    ))]
    Protected { pid: u32 },

    #[snafu(display("invalid PID {pid}"))]
    Pid { pid: u32 },

    #[snafu(display("can't open a handle to PID {pid}"))]
    Handle { pid: u32, source: Errno },

    #[snafu(display("{} PID {pid}", action.label()))]
    Signal {
        action: Action,
        pid: u32,
        source: Errno,
    },
}
