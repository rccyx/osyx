use std::path::PathBuf;

pub use error::Error;
pub use plan::{Choice, Entry, Plan, Request};

mod error;
mod execute;
mod plan;
#[cfg(test)]
#[path = "../../tests/unit/transfer.rs"]
mod tests;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation {
    Copy,
    Move,
    Remove,
}

#[derive(Clone, Debug)]
pub struct Progress {
    pub path: PathBuf,
    pub finished: u64,
    pub total: u64,
    pub completed: usize,
    pub count: usize,
}

impl Operation {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Copy => "Copy",
            Self::Move => "Move",
            Self::Remove => "Remove",
        }
    }

    #[must_use]
    pub const fn command(self) -> &'static str {
        match self {
            Self::Copy => "cpw",
            Self::Move => "mvw",
            Self::Remove => "rmw",
        }
    }
}
