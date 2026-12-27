use super::activation::Activation;
use crate::{
    model::{Device, Network, Security},
    prompt::Prompt,
    wireless::{
        Notice,
        bus::{self, Bus, Object, Properties},
        flow::{self, CanceledSnafu, Limit},
        nm::{
            AP, Error,
            error::{
                CallSnafu, NetworkChangedSnafu, SavedExistsSnafu,
                UnsupportedSnafu,
            },
            path,
            profile::{self, SECURITY, Settings, WIRELESS},
            properties,
            radio::{self, KEY_PSK},
            root, variant,
        },
    },
};
use snafu::{ResultExt, ensure};
use std::{sync::mpsc::Sender, time::Duration};
use tokio::sync::oneshot;
use zbus::{OwnedObjectPath, Proxy};
use zeroize::Zeroizing;

pub(super) struct Start<'a> {
    pub network: &'a Network,
    pub device: &'a Device,
    pub hidden: bool,
    pub cancel: &'a mut oneshot::Receiver<()>,
    pub notices: &'a Sender<Notice>,
}

pub(super) struct Existing<'a> {
    pub profile: &'a str,
    pub device: &'a str,
    pub ap: &'a str,
}

struct Credentials<'a> {
    ssid: Vec<u8>,
    security: &'a Security,
    sae: bool,
    hidden: bool,
    password: Option<&'a str>,
}

struct Ask<'a> {
    network: &'a Network,
    notices: &'a Sender<Notice>,
}

struct Add<'a> {
    settings: Settings,
    device: &'a Device,
    network: &'a Network,
}

const ACKNOWLEDGE: Limit = Limit {
    step: "activation request",
    duration: Duration::from_secs(5),
};

pub(super) async fn activate(
    bus: &Bus,
    start: Start<'_>,
) -> Result<Activation, Error> {
    let Start {
        network,
        device,
        hidden,
        cancel,
        notices,
    } = start;
    let object = Object {
        path: &network.path,
        interface: AP,
    };
    let ap =
        flow::cancellable(cancel, properties(bus, object)).await?;
    let ssid: Vec<u8> = bus::required(&ap, "Ssid")?;
    ensure!(
        radio::security(&ap)? == network.security
            && profile::ssid_name(&ssid) == network.name,
        NetworkChangedSnafu
    );
    let manager = flow::cancellable(cancel, root(bus)).await?;
    if let Some(known) = &network.known {
        let reuse = Existing {
            profile: known,
            device: &device.path,
            ap: &network.path,
        };
        return existing(&manager, reuse).await;
    }
    let saved = flow::cancellable(cancel, profile::list(bus)).await?;
    let duplicate = saved.iter().any(|known| {
        known.name == network.name
            && known.security == network.security
    });
    ensure!(!duplicate, SavedExistsSnafu);
    let ask = Ask { network, notices };
    let password = flow::cancellable(cancel, _password(ask)).await?;
    let rsn: u32 = bus::required(&ap, "RsnFlags")?;
    let wpa: u32 = bus::required(&ap, "WpaFlags")?;
    let settings = _settings(Credentials {
        ssid,
        security: &network.security,
        sae: (wpa | rsn) & KEY_PSK == 0,
        hidden,
        password: password.as_deref().map(String::as_str),
    })?;
    let add = Add {
        settings,
        device,
        network,
    };
    _add(&manager, add).await
}

async fn _add(
    manager: &Proxy<'_>,
    add: Add<'_>,
) -> Result<Activation, Error> {
    let Add {
        settings,
        device,
        network,
    } = add;
    let options =
        Properties::from([("persist".into(), variant("memory")?)]);
    let args = (
        settings,
        path(&device.path)?,
        path(&network.path)?,
        options,
    );
    let request = manager.call("AddAndActivateConnection2", &args);
    let added: (OwnedObjectPath, OwnedObjectPath, Properties) =
        flow::within(ACKNOWLEDGE, async {
            request.await.context(CallSnafu {
                method: "AddAndActivateConnection2",
            })
        })
        .await?;
    let (created, active, _result) = added;
    Ok(Activation {
        active,
        created: Some(created),
    })
}

pub(super) async fn existing(
    manager: &Proxy<'_>,
    existing: Existing<'_>,
) -> Result<Activation, Error> {
    let args = (
        path(existing.profile)?,
        path(existing.device)?,
        path(existing.ap)?,
    );
    let request = manager.call("ActivateConnection", &args);
    let active = flow::within(ACKNOWLEDGE, async {
        request.await.context(CallSnafu {
            method: "ActivateConnection",
        })
    })
    .await?;
    Ok(Activation {
        active,
        created: None,
    })
}

// a closed prompt means the person walked away or the front end is gone,
// both are cancellations
async fn _password(
    ask: Ask<'_>,
) -> Result<Option<Zeroizing<String>>, Error> {
    let Ask { network, notices } = ask;
    match &network.security {
        Security::Psk => (),
        Security::Open | Security::Owe => return Ok(None),
        security => {
            return UnsupportedSnafu {
                security: security.clone(),
            }
            .fail();
        }
    }
    let name = network.name.as_str();
    let (reply, response) = oneshot::channel();
    let prompt = Prompt {
        title: format!(
            "Wi-Fi password: {}",
            ::tui::escape_control(name)
        ),
        username: false,
        reply,
    };
    notices
        .send(Notice::Prompt(prompt))
        .map_err(|_closed| CanceledSnafu.build())?;
    let answer =
        response.await.map_err(|_dropped| CanceledSnafu.build())?;
    Ok(Some(answer.password))
}

fn _settings(
    credentials: Credentials<'_>,
) -> Result<Settings, Error> {
    let Credentials {
        ssid,
        security,
        sae,
        hidden,
        password,
    } = credentials;
    let mut wifi =
        Properties::from([("ssid".into(), variant(ssid)?)]);
    if hidden {
        wifi.insert("hidden".into(), variant(true)?);
    }
    let mut settings = Settings::from([(WIRELESS.into(), wifi)]);
    let key = match security {
        Security::Psk if sae => "sae",
        Security::Psk => "wpa-psk",
        Security::Owe => "owe",
        _ => return Ok(settings),
    };
    let mut keys =
        Properties::from([("key-mgmt".into(), variant(key)?)]);
    if let Some(password) = password {
        keys.insert("psk".into(), variant(password)?);
    }
    settings.insert(SECURITY.into(), keys);
    Ok(settings)
}
