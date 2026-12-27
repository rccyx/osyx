use super::{Engine, Kind, Resource, inventory::UNTAGGED};
use bollard::{
    errors::Error::DockerResponseServerError,
    models::ContainerStateStatusEnum,
    query_parameters::{
        ListContainersOptionsBuilder, RemoveImageOptions,
        RemoveImageOptionsBuilder, RemoveVolumeOptions,
    },
};
use error::{
    ContainerStateSnafu, InUseSnafu, InspectSnafu,
    NetworkReadOnlySnafu, NotStoppedSnafu, RemoveSnafu, StopSnafu,
    TagMovedSnafu, TagsChangedSnafu, UntagSnafu, UsageSnafu,
    VolumeAgeSnafu, VolumeChangedSnafu,
};
use snafu::{IntoError, OptionExt, ResultExt, ensure};

pub use error::Error;
pub use plan::{Plan, Scope};

mod error;
mod plan;

pub struct Removal {
    pub removed: usize,
    pub failures: Vec<Failure>,
}

pub struct Failure {
    pub target: Resource,
    pub error: Error,
}

#[derive(Clone, Copy)]
struct RemovalTarget<'a> {
    target: &'a Resource,
    scope: &'a Scope,
}

struct Tag<'a> {
    image: &'a str,
    name: &'a str,
}

impl Engine {
    pub async fn remove(&self, plan: Plan) -> Removal {
        _remove_all(self, plan).await
    }

    async fn _remove(
        &self,
        request: RemovalTarget<'_>,
    ) -> Result<(), Error> {
        match request.target.kind {
            Kind::Container => self._remove_container(request).await,
            Kind::Image => self._remove_image(request).await,
            Kind::Volume => self._remove_volume(request).await,
            Kind::Network => NetworkReadOnlySnafu {
                name: &request.target.name,
            }
            .fail(),
        }
    }

    async fn _remove_container(
        &self,
        request: RemovalTarget<'_>,
    ) -> Result<(), Error> {
        let RemovalTarget { target, scope } = request;
        let docker = &self._docker;
        let id = target.id.as_str();
        let kind = Kind::Container;
        let current = docker
            .inspect_container(id, None)
            .await
            .context(InspectSnafu { kind, id })?;
        let state =
            current.state.context(ContainerStateSnafu { id })?;
        if matches!(scope, Scope::Wipe(_))
            && state.running == Some(true)
        {
            self._stop(id).await?;
        } else {
            ensure!(
                matches!(
                    state.status,
                    Some(
                        ContainerStateStatusEnum::CREATED
                            | ContainerStateStatusEnum::EXITED
                            | ContainerStateStatusEnum::DEAD
                    )
                ),
                NotStoppedSnafu { name: &target.name }
            );
        }
        docker
            .remove_container(id, None)
            .await
            .context(RemoveSnafu { kind, id })
    }

    async fn _stop(&self, id: &str) -> Result<(), Error> {
        match self._docker.stop_container(id, None).await {
            // 304 means it already stopped on its own since the check
            Ok(())
            | Err(DockerResponseServerError {
                status_code: 304,
                ..
            }) => Ok(()),
            Err(source) => Err(StopSnafu { id }.into_error(source)),
        }
    }

    async fn _remove_image(
        &self,
        request: RemovalTarget<'_>,
    ) -> Result<(), Error> {
        let RemovalTarget { target, scope } = request;
        let id = target.id.as_str();
        let kind = Kind::Image;
        let current = self
            ._docker
            .inspect_image(id)
            .await
            .context(InspectSnafu { kind, id })?;
        let mut tags = current.repo_tags.unwrap_or_default();
        tags.retain(|tag| tag != UNTAGGED);
        tags.sort_unstable();
        ensure!(
            tags == target.tags,
            TagsChangedSnafu { name: &target.name }
        );
        // a multi-tag image may back a container under another tag
        if matches!(scope, Scope::Clean) || tags.len() > 1 {
            self._ensure_unused(target).await?;
        }
        for name in tags.iter().skip(1) {
            self._untag(Tag { image: id, name }).await?;
        }
        self._docker
            .remove_image(id, Some(_keep_parents()), None)
            .await
            .context(RemoveSnafu { kind, id })?;
        Ok(())
    }

    async fn _ensure_unused(
        &self,
        target: &Resource,
    ) -> Result<(), Error> {
        let id = &target.id;
        let options =
            ListContainersOptionsBuilder::default().all(true).build();
        let containers = self
            ._docker
            .list_containers(Some(options))
            .await
            .context(UsageSnafu { id })?;
        ensure!(
            containers
                .iter()
                .all(|row| row.image_id.as_ref() != Some(id)),
            InUseSnafu { name: &target.name }
        );
        Ok(())
    }

    async fn _untag(&self, tag: Tag<'_>) -> Result<(), Error> {
        let Tag { image, name } = tag;
        let docker = &self._docker;
        let current = docker.inspect_image(name).await.context(
            InspectSnafu {
                kind: Kind::Image,
                id: name,
            },
        )?;
        ensure!(
            current.id.as_deref() == Some(image),
            TagMovedSnafu { tag: name }
        );
        docker
            .remove_image(name, Some(_keep_parents()), None)
            .await
            .context(UntagSnafu { tag: name })?;
        Ok(())
    }

    async fn _remove_volume(
        &self,
        request: RemovalTarget<'_>,
    ) -> Result<(), Error> {
        let RemovalTarget { target, scope } = request;
        let id = target.id.as_str();
        let kind = Kind::Volume;
        let name = &target.name;
        let current = self
            ._docker
            .inspect_volume(id)
            .await
            .context(InspectSnafu { kind, id })?;
        ensure!(
            current.created_at == target.volume_stamp
                && current.driver == target.details,
            VolumeChangedSnafu { name }
        );
        if matches!(scope, Scope::Clean) {
            ensure!(
                target
                    .created
                    .is_some_and(|created| created < plan::cutoff()),
                VolumeAgeSnafu { name }
            );
        }
        self._docker
            .remove_volume(id, None::<RemoveVolumeOptions>)
            .await
            .context(RemoveSnafu { kind, id })
    }
}

// each target stands alone, so one failure never stops the rest
async fn _remove_all(engine: &Engine, plan: Plan) -> Removal {
    let Plan { scope, targets, .. } = plan;
    let mut removal = Removal {
        removed: 0,
        failures: Vec::new(),
    };
    for target in targets {
        let request = RemovalTarget {
            target: &target,
            scope: &scope,
        };
        match engine._remove(request).await {
            Ok(()) => {
                removal.removed = removal.removed.saturating_add(1);
            }
            Err(error) => {
                removal.failures.push(Failure { target, error });
            }
        }
    }
    removal
}

fn _keep_parents() -> RemoveImageOptions {
    RemoveImageOptionsBuilder::default().noprune(true).build()
}
