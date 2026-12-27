use super::{
    error::{Error, StateDirectorySnafu},
    known, read,
};
use crate::{
    model::{ConnectedShare, Device, Known, Outcome, Security},
    qr::{self, Wifi},
    wireless::bus::{self, Bus},
};
use snafu::ResultExt;
use std::path::PathBuf;

pub(super) struct Connected<'a> {
    pub device: &'a Device,
    pub share: ConnectedShare,
}

struct WifiShare<'a> {
    wifi: Wifi<'a>,
    directory: Option<PathBuf>,
}

pub(super) async fn connected(
    bus: &Bus,
    request: Connected<'_>,
) -> Result<Outcome, Error> {
    let Connected { device, share } = request;
    let snapshot = read(bus).await?;
    let network = share.network(snapshot.connected(device))?;
    let wifi = Wifi::connected(network, snapshot.profile(network));
    _encode(
        bus,
        WifiShare {
            wifi,
            directory: share.directory,
        },
    )
    .await
}

pub(super) async fn saved(
    bus: &Bus,
    known: &Known,
) -> Result<Outcome, Error> {
    let proxy = known::checked(bus, known).await?;
    let hidden = bus::get(&proxy, "Hidden").await?;
    let wifi = Wifi {
        hidden,
        ..Wifi::from(known)
    };
    _encode(
        bus,
        WifiShare {
            wifi,
            directory: None,
        },
    )
    .await
}

async fn _encode(
    bus: &Bus,
    share: WifiShare<'_>,
) -> Result<Outcome, Error> {
    let WifiShare { wifi, directory } = share;
    let directory = match (wifi.security, directory) {
        (Security::Psk, None) => Some(
            bus.state_directory()
                .await
                .context(StateDirectorySnafu)?,
        ),
        (_, directory) => directory,
    };
    Ok(Outcome::Qr(qr::share(wifi, directory.as_deref())?))
}
