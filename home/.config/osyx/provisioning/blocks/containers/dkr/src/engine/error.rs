use super::{Kind, Lifecycle, removal, shell};
use bollard::errors::Error as Docker;
use nix::errno::Errno;
use snafu::Snafu;
use std::{io, path::PathBuf, process::ExitStatus};
use tokio::task::JoinError;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display(
        "dkr needs a Unix Docker socket, got {endpoint}"
    ))]
    Endpoint { endpoint: String },

    #[snafu(display("can't connect to Docker at {endpoint}"))]
    Connect { endpoint: String, source: Docker },

    #[snafu(display("can't inspect {} {id}", kind.noun()))]
    Inspect {
        kind: Kind,
        id: String,
        source: Docker,
    },

    #[snafu(display("can't render {} {id} as JSON", kind.noun()))]
    Render {
        kind: Kind,
        id: String,
        source: serde_json::Error,
    },

    #[snafu(display("can't list processes in container {id}"))]
    Processes { id: String, source: Docker },

    #[snafu(display("can't {} container {id}", action.verb()))]
    Lifecycle {
        action: Lifecycle,
        id: String,
        source: Docker,
    },

    #[snafu(display("can't list Docker resources"))]
    List { source: Docker },

    #[snafu(display("Docker listed a container without an ID"))]
    ContainerId,

    #[snafu(display("Docker listed a network without an ID"))]
    NetworkId,

    #[snafu(display("enter an absolute container path, got {path}"))]
    RelativePath { path: String },

    #[snafu(display("{} isn't an existing directory", path.display()))]
    Destination { path: PathBuf },

    #[snafu(display("can't stage the copy in {}", path.display()))]
    Stage { path: PathBuf, source: io::Error },

    #[snafu(display("can't download {path} from container {id}"))]
    Download {
        id: String,
        path: String,
        source: Docker,
    },

    #[snafu(display("can't write the archive in {}", path.display()))]
    Write { path: PathBuf, source: io::Error },

    #[snafu(display("can't extract the container archive"))]
    Extract { source: io::Error },

    #[snafu(display(
        "expected one top-level archive entry, found {count}"
    ))]
    Roots { count: usize },

    #[snafu(display("can't publish {}", path.display()))]
    Publish { path: PathBuf, source: Errno },

    #[snafu(display("the copy task stopped before finishing"))]
    CopyTask { source: JoinError },

    #[snafu(display("can't run docker compose {step}"))]
    ComposeRun { step: String, source: io::Error },

    #[snafu(display(
        "docker compose config failed ({status}): {stderr}"
    ))]
    ComposeConfig { status: ExitStatus, stderr: String },

    #[snafu(display("can't read the resolved Compose project"))]
    ComposeModel { source: serde_json::Error },

    #[snafu(display("the Compose project has no name"))]
    ComposeName,

    #[snafu(display("the Compose project has no services"))]
    ComposeServices,

    #[snafu(display("can't read the working directory"))]
    WorkingDirectory { source: io::Error },

    #[snafu(display("the Compose project changed since review"))]
    ComposeChanged,

    #[snafu(display("docker compose {step} failed ({status})"))]
    ComposeFailed { step: String, status: ExitStatus },

    #[snafu(transparent)]
    Shell { source: shell::Error },

    #[snafu(transparent)]
    Removal { source: removal::Error },
}
