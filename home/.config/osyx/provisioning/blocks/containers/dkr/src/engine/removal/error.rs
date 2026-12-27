use super::super::Kind;
use bollard::errors::Error as Docker;
use snafu::Snafu;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("select a resource"))]
    NothingSelected,

    #[snafu(display(
        "remove stopped containers and unused images or volumes"
    ))]
    NotRemovable,

    #[snafu(display("network {name} is read-only"))]
    NetworkReadOnly { name: String },

    #[snafu(display("can't inspect {} {id} before removal", kind.noun()))]
    Inspect {
        kind: Kind,
        id: String,
        source: Docker,
    },

    #[snafu(display("container {id} reports no state"))]
    ContainerState { id: String },

    #[snafu(display("container {name} is no longer stopped"))]
    NotStopped { name: String },

    #[snafu(display("can't stop container {id}"))]
    Stop { id: String, source: Docker },

    #[snafu(display("can't remove {} {id}", kind.noun()))]
    Remove {
        kind: Kind,
        id: String,
        source: Docker,
    },

    #[snafu(display("image {name} has different tags since review"))]
    TagsChanged { name: String },

    #[snafu(display("can't check whether image {id} is in use"))]
    Usage { id: String, source: Docker },

    #[snafu(display("image {name} is in use"))]
    InUse { name: String },

    #[snafu(display("image tag {tag} moved since review"))]
    TagMoved { tag: String },

    #[snafu(display("can't untag {tag}"))]
    Untag { tag: String, source: Docker },

    #[snafu(display("volume {name} changed since review"))]
    VolumeChanged { name: String },

    #[snafu(display("volume {name} is outside the reviewed age"))]
    VolumeAge { name: String },
}
