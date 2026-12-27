use super::{
    super::{
        Error,
        error::{ContainerIdSnafu, NetworkIdSnafu},
    },
    CreatedSnafu, Key, Kind, MIB, Resource, State, UNTAGGED, Warning,
};
use bollard::models::{
    ContainerSummary, ContainerSummaryStateEnum, ImageSummary,
    Network, Volume,
};
use snafu::{OptionExt, ResultExt};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

pub(super) fn attachments(
    container: ContainerSummary,
) -> impl Iterator<Item = Key> {
    let images = container.image_id.into_iter().map(|id| Key {
        kind: Kind::Image,
        id,
    });
    let volumes = container
        .mounts
        .into_iter()
        .flatten()
        .filter_map(|mount| mount.name)
        .map(|id| Key {
            kind: Kind::Volume,
            id,
        });
    let networks = container
        .network_settings
        .and_then(|settings| settings.networks)
        .into_iter()
        .flatten()
        .filter_map(|(_, endpoint)| endpoint.network_id)
        .map(|id| Key {
            kind: Kind::Network,
            id,
        });
    images.chain(volumes).chain(networks)
}

pub(super) fn container(
    container: &ContainerSummary,
) -> Result<Resource, Error> {
    let id = container.id.clone().context(ContainerIdSnafu)?;
    let name = container
        .names
        .as_ref()
        .and_then(|names| names.first())
        .map_or_else(
            || _short(&id).to_owned(),
            |name| name.trim_start_matches('/').to_owned(),
        );
    let state = match container.state {
        Some(ContainerSummaryStateEnum::RUNNING) => State::Running,
        Some(
            ContainerSummaryStateEnum::CREATED
            | ContainerSummaryStateEnum::EXITED
            | ContainerSummaryStateEnum::DEAD,
        ) => State::Stopped,
        _ => State::Other,
    };
    Ok(Resource {
        id,
        name,
        kind: Kind::Container,
        details: _details(container),
        state,
        created: container.created,
        ..Resource::default()
    })
}

fn _details(container: &ContainerSummary) -> String {
    let ports = container
        .ports
        .iter()
        .flatten()
        .filter_map(|port| {
            port.public_port.map(|public| {
                format!("{public}→{}", port.private_port)
            })
        })
        .collect::<Vec<_>>()
        .join(", ");
    let mounts = container.mounts.as_ref().map_or(0, Vec::len);
    [
        container.status.as_deref().unwrap_or("state unavailable"),
        container.image.as_deref().unwrap_or("image unavailable"),
        &ports,
        &format!("{mounts} mounts"),
    ]
    .into_iter()
    .filter(|field| !field.is_empty())
    .collect::<Vec<_>>()
    .join(" · ")
}

pub(super) fn image(image: ImageSummary) -> Resource {
    let mut tags: Vec<_> = image
        .repo_tags
        .into_iter()
        .filter(|tag| tag != UNTAGGED)
        .collect();
    tags.sort_unstable();
    let name = if tags.is_empty() {
        _short(&image.id).into()
    } else {
        tags.join(", ")
    };
    Resource {
        id: image.id,
        name,
        kind: Kind::Image,
        details: format!("{} MiB", image.size / MIB),
        tags,
        size: image.size,
        created: Some(image.created),
        ..Resource::default()
    }
}

pub(super) fn volume(
    volume: Volume,
    warnings: &mut Vec<Warning>,
) -> Resource {
    // an unreadable stamp leaves the age unknown, so cleanup skips it
    let created = _created(&volume).unwrap_or_else(|warning| {
        warnings.push(warning);
        None
    });
    Resource {
        id: volume.name.clone(),
        name: volume.name,
        kind: Kind::Volume,
        details: volume.driver,
        created,
        volume_stamp: volume.created_at,
        ..Resource::default()
    }
}

fn _created(volume: &Volume) -> Result<Option<i64>, Warning> {
    let Some(stamp) = volume.created_at.as_deref() else {
        return Ok(None);
    };
    let created = OffsetDateTime::parse(stamp, &Rfc3339).context(
        CreatedSnafu {
            volume: &volume.name,
            stamp,
        },
    )?;
    Ok(Some(created.unix_timestamp()))
}

pub(super) fn network(network: Network) -> Result<Resource, Error> {
    let id = network.id.context(NetworkIdSnafu)?;
    let name = network.name.unwrap_or_else(|| _short(&id).into());
    let subnets = network
        .ipam
        .and_then(|ipam| ipam.config)
        .into_iter()
        .flatten()
        .filter_map(|config| config.subnet)
        .collect::<Vec<_>>()
        .join(", ");
    let details = format!(
        "{}  {subnets}",
        network.driver.as_deref().unwrap_or("driver unavailable")
    );
    Ok(Resource {
        id,
        name,
        kind: Kind::Network,
        details,
        ..Resource::default()
    })
}

fn _short(id: &str) -> &str {
    let id = id.strip_prefix("sha256:").unwrap_or(id);
    id.get(..12).unwrap_or(id)
}
