use super::{Engine, Error, error::ListSnafu};
use bollard::{
    models::ContainerSummary,
    query_parameters::{
        ListContainersOptionsBuilder, ListImagesOptionsBuilder,
        ListVolumesOptions,
    },
};
use snafu::{ResultExt, Snafu};
use std::collections::BTreeMap;

mod convert;

#[derive(Default)]
pub struct Inventory {
    pub resources: BTreeMap<Key, Resource>,
    pub warnings: Vec<Warning>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Key {
    pub kind: Kind,
    pub id: String,
}

#[derive(
    Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd,
)]
pub enum Kind {
    #[default]
    Container,
    Image,
    Volume,
    Network,
}

#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub enum State {
    Running,
    Stopped,
    #[default]
    Other,
}

#[derive(Clone, Default)]
pub struct Resource {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub details: String,
    pub used_by: Vec<String>,
    pub created: Option<i64>,
    pub state: State,
    pub size: i64,
    pub tags: Vec<String>,
    pub volume_stamp: Option<String>,
}

#[derive(Debug, Snafu)]
pub enum Warning {
    #[snafu(display("{message}"))]
    Docker { message: String },

    #[snafu(display(
        "volume {volume} has an unreadable creation time {stamp}"
    ))]
    Created {
        volume: String,
        stamp: String,
        source: time::error::Parse,
    },
}

struct Listing {
    containers: Vec<ContainerSummary>,
    remaining: Vec<Resource>,
}

pub(super) const UNTAGGED: &str = "<none>:<none>";

const MIB: i64 = 1_048_576;

impl Engine {
    pub async fn inventory(&self) -> Result<Inventory, Error> {
        let docker = &self._docker;
        let (containers, images, volumes, networks) =
            tokio::try_join!(
                docker.list_containers(Some(
                    ListContainersOptionsBuilder::default()
                        .all(true)
                        .build()
                )),
                docker.list_images(Some(
                    ListImagesOptionsBuilder::default()
                        .all(true)
                        .build()
                )),
                docker.list_volumes(None::<ListVolumesOptions>),
                docker.list_networks(None),
            )
            .context(ListSnafu)?;
        let mut warnings: Vec<_> = volumes
            .warnings
            .into_iter()
            .flatten()
            .map(|message| Warning::Docker { message })
            .collect();
        let volumes = volumes.volumes.into_iter().flatten();
        let networks = networks
            .into_iter()
            .map(convert::network)
            .collect::<Result<Vec<_>, _>>()?;
        let remaining =
            images
                .into_iter()
                .map(convert::image)
                .chain(volumes.map(|volume| {
                    convert::volume(volume, &mut warnings)
                }))
                .chain(networks)
                .collect();
        Ok(Inventory {
            resources: _resources(Listing {
                containers,
                remaining,
            })?,
            warnings,
        })
    }
}

impl Kind {
    pub const ALL: [Self; 4] =
        [Self::Container, Self::Image, Self::Volume, Self::Network];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Container => "Containers",
            Self::Image => "Images",
            Self::Volume => "Volumes",
            Self::Network => "Networks",
        }
    }

    pub const fn noun(self) -> &'static str {
        match self {
            Self::Container => "container",
            Self::Image => "image",
            Self::Volume => "volume",
            Self::Network => "network",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Container => Self::Image,
            Self::Image => Self::Volume,
            Self::Volume => Self::Network,
            Self::Network => Self::Container,
        }
    }
}

impl Resource {
    pub fn key(&self) -> Key {
        Key {
            kind: self.kind,
            id: self.id.clone(),
        }
    }

    pub fn review(&self) -> String {
        if self.kind == Kind::Volume {
            return format!("{}  {}", self.kind.title(), self.name);
        }
        format!("{}  {}  {}", self.kind.title(), self.name, self.id)
    }
}

impl Warning {
    // docker's own warnings mean the listing may be incomplete, while
    // an unreadable timestamp only leaves one volume's age unknown
    pub const fn blocks_cleanup(&self) -> bool {
        matches!(self, Self::Docker { .. })
    }
}

fn _resources(
    listing: Listing,
) -> Result<BTreeMap<Key, Resource>, Error> {
    let Listing {
        containers,
        remaining,
    } = listing;
    let mut resources = BTreeMap::new();
    let mut attachments = BTreeMap::<Key, Vec<String>>::new();
    for container in containers {
        let resource = convert::container(&container)?;
        for key in convert::attachments(container) {
            attachments
                .entry(key)
                .or_default()
                .push(resource.name.clone());
        }
        resources.insert(resource.key(), resource);
    }
    for mut resource in remaining {
        let key = resource.key();
        resource.used_by =
            attachments.remove(&key).unwrap_or_default();
        resource.used_by.sort_unstable();
        resource.used_by.dedup();
        resources.insert(key, resource);
    }
    Ok(resources)
}
