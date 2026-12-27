use super::{
    Notice,
    error::{CallSnafu, Error, OpenSnafu, PathSnafu, ServeSnafu},
};
use crate::{
    prompt::{Answer, Prompt},
    wireless::bus::{Bus, NETWORK, SERVICE},
};
use snafu::ResultExt;
use std::sync::mpsc::Sender;
use tokio::sync::{oneshot, watch};
use zbus::{Connection, OwnedObjectPath, Proxy, message::Header};

pub(super) struct Target {
    pub ssid: String,
    pub device: String,
    pub network: Option<String>,
    pub notices: Sender<Notice>,
}

struct Credentials {
    _notices: Sender<Notice>,
    _ssid: String,
    _device: String,
    _network: Option<String>,
    _owner: String,
    _cancel: watch::Sender<bool>,
}

struct Challenge<'a> {
    path: OwnedObjectPath,
    header: Header<'a>,
    connection: &'a Connection,
    title: &'a str,
    username: bool,
}

struct Identify<'a> {
    connection: &'a Connection,
    path: OwnedObjectPath,
}

struct Registration<'a> {
    owner: &'a str,
    method: &'static str,
}

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "net.connman.iwd.Agent.Error")]
enum AgentError {
    Canceled(String),
}

const PATH: &str = "/net/osyx/Agent";
const DBUS: &str = "org.freedesktop.DBus";
const DBUS_PATH: &str = "/org/freedesktop/DBus";
const AGENTS: &str = "net.connman.iwd.AgentManager";
const AGENTS_PATH: &str = "/net/connman/iwd";

pub(super) async fn register(
    bus: &Bus,
    target: Target,
) -> Result<String, Error> {
    let dbus = Proxy::new_owned(
        bus.connection.clone(),
        DBUS,
        DBUS_PATH,
        DBUS,
    )
    .await
    .context(OpenSnafu { interface: DBUS })?;
    let owner: String = dbus
        .call("GetNameOwner", &(SERVICE,))
        .await
        .context(CallSnafu {
            method: "GetNameOwner",
        })?;
    let (cancel, _) = watch::channel(false);
    let credentials = Credentials {
        _notices: target.notices,
        _ssid: target.ssid,
        _device: target.device,
        _network: target.network,
        _owner: owner.clone(),
        _cancel: cancel,
    };
    bus.connection
        .object_server()
        .at(PATH, credentials)
        .await
        .context(ServeSnafu)?;
    _registration(
        bus,
        Registration {
            owner: &owner,
            method: "RegisterAgent",
        },
    )
    .await?;
    Ok(owner)
}

pub(super) async fn unregister(
    bus: &Bus,
    owner: &str,
) -> Result<(), Error> {
    _registration(
        bus,
        Registration {
            owner,
            method: "UnregisterAgent",
        },
    )
    .await
}

async fn _registration(
    bus: &Bus,
    registration: Registration<'_>,
) -> Result<(), Error> {
    let Registration { owner, method } = registration;
    let proxy =
        Proxy::new(&bus.connection, owner, AGENTS_PATH, AGENTS)
            .await
            .context(OpenSnafu { interface: AGENTS })?;
    let path = OwnedObjectPath::try_from(PATH)
        .context(PathSnafu { path: PATH })?;
    proxy
        .call(method, &(path,))
        .await
        .context(CallSnafu { method })
}

// iwd only understands Canceled from an agent, so every way a request can
// go wrong is answered with it and the connect call reports the outcome
#[expect(
    clippy::too_many_arguments,
    clippy::needless_pass_by_value,
    reason = "iwd fixes the arguments, zbus adds the header and connection"
)]
#[zbus::interface(name = "net.connman.iwd.Agent")]
impl Credentials {
    #[zbus(name = "RequestPassphrase")]
    async fn _request_passphrase(
        &self,
        path: OwnedObjectPath,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<String, AgentError> {
        self._password(Challenge {
            path,
            header,
            connection,
            title: "Wi-Fi password",
            username: false,
        })
        .await
    }

    #[zbus(name = "RequestPrivateKeyPassphrase")]
    async fn _request_private_key_passphrase(
        &self,
        path: OwnedObjectPath,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<String, AgentError> {
        self._password(Challenge {
            path,
            header,
            connection,
            title: "Private key passphrase",
            username: false,
        })
        .await
    }

    #[zbus(
        name = "RequestUserNameAndPassword",
        out_args("username", "password")
    )]
    async fn _request_username_and_password(
        &self,
        path: OwnedObjectPath,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(String, String), AgentError> {
        let mut answer = self
            ._ask(Challenge {
                path,
                header,
                connection,
                title: "Enterprise credentials",
                username: true,
            })
            .await?;
        Ok((answer.username, std::mem::take(&mut *answer.password)))
    }

    #[zbus(name = "RequestUserPassword")]
    async fn _request_user_password(
        &self,
        path: OwnedObjectPath,
        username: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<String, AgentError> {
        let title = format!(
            "Password for {}",
            ::tui::escape_control(&username)
        );
        self._password(Challenge {
            path,
            header,
            connection,
            title: &title,
            username: false,
        })
        .await
    }

    #[zbus(name = "Cancel")]
    fn _cancel_request(
        &self,
        _reason: String,
        #[zbus(header)] header: Header<'_>,
    ) {
        if self._valid_sender(&header) {
            self._cancel.send_replace(true);
        }
    }

    #[zbus(name = "Release")]
    fn _release(&self, #[zbus(header)] header: Header<'_>) {
        if self._valid_sender(&header) {
            self._cancel.send_replace(true);
        }
    }
}

impl Credentials {
    async fn _password(
        &self,
        challenge: Challenge<'_>,
    ) -> Result<String, AgentError> {
        let mut answer = self._ask(challenge).await?;
        Ok(std::mem::take(&mut *answer.password))
    }

    async fn _ask(
        &self,
        challenge: Challenge<'_>,
    ) -> Result<Answer, AgentError> {
        let Challenge {
            path,
            header,
            connection,
            title,
            username,
        } = challenge;
        let foreign = self
            ._network
            .as_ref()
            .is_some_and(|expected| expected != path.as_str());
        if !self._valid_sender(&header) || foreign {
            return Err(_canceled());
        }
        let name =
            self._identify(Identify { connection, path }).await?;
        let mut cancel = self._cancel.subscribe();
        if *cancel.borrow() {
            return Err(_canceled());
        }
        let (reply, response) = oneshot::channel();
        let prompt = Prompt {
            title: format!(
                "{title}: {}",
                ::tui::escape_control(&name)
            ),
            username,
            reply,
        };
        self._notices
            .send(Notice::Prompt(prompt))
            .map_err(|_closed| _canceled())?;
        tokio::select! {
            answer = response => answer.map_err(|_dropped| _canceled()),
            _ = cancel.changed() => Err(_canceled()),
        }
    }

    async fn _identify(
        &self,
        identify: Identify<'_>,
    ) -> Result<String, AgentError> {
        let Identify { connection, path } = identify;
        let proxy = Proxy::new_owned(
            connection.clone(),
            self._owner.clone(),
            path,
            NETWORK,
        )
        .await
        .map_err(|_unreachable| _canceled())?;
        let name: String = proxy
            .get_property("Name")
            .await
            .map_err(|_unreadable| _canceled())?;
        let device: OwnedObjectPath = proxy
            .get_property("Device")
            .await
            .map_err(|_unreadable| _canceled())?;
        if self._ssid != name || self._device != device.as_str() {
            return Err(_canceled());
        }
        Ok(name)
    }

    fn _valid_sender(&self, header: &Header<'_>) -> bool {
        header
            .sender()
            .is_some_and(|sender| sender.as_str() == self._owner)
    }
}

fn _canceled() -> AgentError {
    AgentError::Canceled("authentication canceled".to_owned())
}
