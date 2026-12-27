use super::{
    Error,
    error::{
        CallSnafu, NoActiveProfileSnafu, NoSecretSnafu,
        StateDirectorySnafu, UnsavedSnafu,
    },
    profile::{self, SECURITY, Settings},
    snapshot,
};
use crate::{
    model::{ConnectedShare, Device, Known, Outcome},
    qr::{self, Wifi},
    wireless::bus::{self, Bus},
};
use snafu::{OptionExt, ResultExt, ensure};
use zbus::Proxy;
use zeroize::Zeroizing;

pub(super) struct Connected<'a> {
    pub device: &'a Device,
    pub share: ConnectedShare,
}

pub(super) async fn saved(
    bus: &Bus,
    known: &Known,
) -> Result<Outcome, Error> {
    let checked = profile::checked(bus, known).await?;
    let unsaved: bool =
        bus::get(&checked.connection, "Unsaved").await?;
    ensure!(!unsaved, UnsavedSnafu);
    _encode(Wifi::from(&checked.profile), Some(&checked.connection))
        .await
}

pub(super) async fn connected(
    bus: &Bus,
    request: Connected<'_>,
) -> Result<Outcome, Error> {
    let Connected { device, share } = request;
    ensure!(share.directory.is_none(), StateDirectorySnafu);
    let snapshot = snapshot::read(bus).await?;
    let network = share.network(snapshot.connected(device))?;
    let known = snapshot.profile(network);
    let wifi = Wifi::connected(network, known);
    if !wifi.requires_passphrase()? {
        return _encode(wifi, None).await;
    }
    let known = known.context(NoActiveProfileSnafu)?;
    let checked = profile::checked(bus, known).await?;
    _encode(wifi, Some(&checked.connection)).await
}

async fn _encode(
    wifi: Wifi<'_>,
    connection: Option<&Proxy<'_>>,
) -> Result<Outcome, Error> {
    let password = match (wifi.requires_passphrase()?, connection) {
        (false, _) => Zeroizing::new(String::new()),
        (true, Some(connection)) => _secret(connection).await?,
        (true, None) => return NoActiveProfileSnafu.fail(),
    };
    Ok(Outcome::Qr(qr::encode(wifi, &password)?))
}

async fn _secret(
    connection: &Proxy<'_>,
) -> Result<Zeroizing<String>, Error> {
    let secrets: Settings = connection
        .call("GetSecrets", &(SECURITY,))
        .await
        .context(CallSnafu {
            method: "GetSecrets",
        })?;
    let security = secrets.get(SECURITY).context(NoSecretSnafu)?;
    Ok(Zeroizing::new(bus::required(security, "psk")?))
}
