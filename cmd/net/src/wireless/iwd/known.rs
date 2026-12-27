use super::error::{CallSnafu, Error, ProfileChangedSnafu, SetSnafu};
use crate::{
    model::{Autoconnect, Known},
    wireless::bus::{self, Bus, KNOWN, Object},
};
use snafu::{ResultExt, ensure};
use zbus::Proxy;

pub(super) async fn forget(
    bus: &Bus,
    known: &Known,
) -> Result<(), Error> {
    checked(bus, known)
        .await?
        .call::<_, _, ()>("Forget", &())
        .await
        .context(CallSnafu { method: "Forget" })
}

pub(super) async fn autoconnect(
    bus: &Bus,
    change: &Autoconnect,
) -> Result<(), Error> {
    checked(bus, &change.known)
        .await?
        .set_property("AutoConnect", change.enabled)
        .await
        .context(SetSnafu {
            name: "AutoConnect",
        })
}

pub(super) async fn checked(
    bus: &Bus,
    known: &Known,
) -> Result<Proxy<'static>, Error> {
    let proxy = bus
        .proxy(Object {
            path: &known.path,
            interface: KNOWN,
        })
        .await?;
    let name: String = bus::get(&proxy, "Name").await?;
    let security: String = bus::get(&proxy, "Type").await?;
    ensure!(
        name == known.name && security == known.security.as_str(),
        ProfileChangedSnafu
    );
    Ok(proxy)
}
