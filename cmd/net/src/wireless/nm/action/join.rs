use super::{
    Scan,
    activation::{self, Finish},
    scan, settings,
};
use crate::{
    model::{
        Device, Known, Network, NetworkTarget, Outcome, Ssid,
        validate_ssid,
    },
    wireless::{
        Notice,
        bus::Bus,
        flow,
        nm::{
            self, Error,
            error::{
                ConnectedChangedSnafu, ForeignNetworkSnafu,
                HiddenMissingSnafu, NoActiveProfileSnafu,
                NotStationSnafu, SaveSnafu,
            },
            profile, radio, root,
        },
    },
};
use snafu::{OptionExt, ResultExt, ensure};
use std::sync::mpsc::Sender;
use tokio::sync::oneshot;

pub(super) struct Join<'a> {
    pub device: &'a Device,
    pub target: Target,
    pub notices: Sender<Notice>,
    pub cancel: oneshot::Receiver<()>,
}

pub(super) enum Target {
    Visible(Network),
    Saved(Known),
    Hidden(String),
}

struct Saved<'a> {
    device: &'a Device,
    known: &'a Known,
    cancel: oneshot::Receiver<()>,
}

struct Profile<'a> {
    device: &'a Device,
    known: &'a Known,
}

struct Directed<'a> {
    device: &'a Device,
    name: &'a str,
    cancel: &'a mut oneshot::Receiver<()>,
}

struct Active<'a> {
    device: &'a Device,
    network: &'a Network,
}

pub(super) async fn connect(
    bus: &Bus,
    join: Join<'_>,
) -> Result<Outcome, Error> {
    let Join {
        device,
        target,
        notices,
        mut cancel,
    } = join;
    ensure!(device.powered && device.station, NotStationSnafu);
    let hidden = matches!(target, Target::Hidden(_));
    let network = match target {
        Target::Saved(known) => {
            let saved = Saved {
                device,
                known: &known,
                cancel,
            };
            _saved(bus, saved).await?;
            return Ok(Outcome::Connected { name: known.name });
        }
        Target::Visible(network) => {
            ensure!(
                network.device == device.path,
                ForeignNetworkSnafu
            );
            network
        }
        Target::Hidden(name) => {
            let directed = Directed {
                device,
                name: &name,
                cancel: &mut cancel,
            };
            _hidden(bus, directed).await?
        }
    };
    if network.connected {
        let active = Active {
            device,
            network: &network,
        };
        _save_active(bus, active).await?;
        return Ok(Outcome::Connected { name: network.name });
    }
    let start = settings::Start {
        network: &network,
        device,
        hidden,
        cancel: &mut cancel,
        notices: &notices,
    };
    let activation = settings::activate(bus, start).await?;
    activation::finish(bus, Finish { activation, cancel }).await?;
    Ok(Outcome::Connected { name: network.name })
}

async fn _saved(bus: &Bus, saved: Saved<'_>) -> Result<(), Error> {
    let Saved {
        device,
        known,
        mut cancel,
    } = saved;
    let current = _current(bus, Profile { device, known });
    if flow::cancellable(&mut cancel, current).await? {
        return Ok(());
    }
    let manager = flow::cancellable(&mut cancel, root(bus)).await?;
    let existing = settings::Existing {
        profile: &known.path,
        device: &device.path,
        ap: "/",
    };
    let activation = settings::existing(&manager, existing).await?;
    activation::finish(bus, Finish { activation, cancel }).await
}

async fn _current(
    bus: &Bus,
    profile: Profile<'_>,
) -> Result<bool, Error> {
    let Profile { device, known } = profile;
    profile::checked(bus, known).await?;
    let radio = radio::radio(bus, &device.path).await?;
    let active = radio.profile_path(bus).await?;
    Ok(active.as_deref() == Some(known.path.as_str())
        && radio.connected()?)
}

async fn _hidden(
    bus: &Bus,
    directed: Directed<'_>,
) -> Result<Network, Error> {
    let Directed {
        device,
        name,
        cancel,
    } = directed;
    validate_ssid(name)?;
    let scanned = scan(
        bus,
        Scan {
            device,
            ssid: Some(name),
        },
    );
    flow::cancellable(cancel, scanned).await?;
    let snapshot = flow::cancellable(cancel, nm::read(bus)).await?;
    let target = NetworkTarget {
        device,
        ssid: Ssid {
            name,
            security: None,
        },
    };
    snapshot
        .network(&target)?
        .cloned()
        .context(HiddenMissingSnafu)
}

async fn _save_active(
    bus: &Bus,
    active: Active<'_>,
) -> Result<(), Error> {
    let Active { device, network } = active;
    if network.known.is_some() {
        return Ok(());
    }
    let radio = radio::radio(bus, &device.path).await?;
    let current = radio.active_ap()?;
    ensure!(
        radio.connected()?
            && current.as_deref() == Some(&network.path),
        ConnectedChangedSnafu
    );
    let path = radio
        .profile_path(bus)
        .await?
        .context(NoActiveProfileSnafu)?;
    profile::open(bus, &path)
        .await?
        .call::<_, _, ()>("Save", &())
        .await
        .context(SaveSnafu)
}
