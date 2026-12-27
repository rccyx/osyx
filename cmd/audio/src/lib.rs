//! Shared Linux audio access and the optional audio mixer application.

mod backend;
pub mod capture;

#[cfg(feature = "cli")]
mod cli;
#[cfg(feature = "cli")]
mod model;
#[cfg(feature = "cli")]
mod server;
#[cfg(feature = "cli")]
mod tui;

#[cfg(feature = "cli")]
pub use cli::{Error, run};
