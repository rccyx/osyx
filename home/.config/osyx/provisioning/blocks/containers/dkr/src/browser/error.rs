use crate::engine;
use snafu::Snafu;
use std::io;
use tokio::task::JoinError;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Terminal { source: tui::Error },

    #[snafu(transparent)]
    Engine { source: engine::Error },

    #[snafu(display("can't read terminal input"))]
    Event { source: io::Error },

    #[snafu(display("the {title} task stopped before finishing"))]
    Task {
        title: &'static str,
        source: JoinError,
    },

    #[snafu(display("select a resource"))]
    NoSelection,

    #[snafu(display("Docker inventory is loading"))]
    Loading,

    #[snafu(display(
        "Docker inventory has outstanding warnings, refresh before cleanup"
    ))]
    Unhealthy,

    #[snafu(display("switch to containers for this action"))]
    ContainersOnly,

    #[snafu(display(
        "shell unavailable while container {name} is in this state"
    ))]
    ShellUnavailable { name: String },

    #[snafu(display("enter an absolute container path"))]
    RelativePath,
}
