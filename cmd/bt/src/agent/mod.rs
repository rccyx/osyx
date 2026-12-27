use crate::{
    bus::{Bus, Endpoint},
    model::Device,
    worker::Notice,
};
use error::{ExportSnafu, ManagerSnafu, PathSnafu, RemoveSnafu};
use snafu::ResultExt;
use std::sync::mpsc::Sender;
use tokio::sync::{oneshot, watch};
use zbus::{OwnedObjectPath, message::Header};

pub use error::Error;
pub use prompt::{Prompt, Question};

mod error;
mod prompt;
#[cfg(test)]
#[path = "../../tests/unit/agent.rs"]
mod tests;

const PATH: &str = "/com/rccyx/bt/agent";
const MANAGER: &str = "/org/bluez";
const MANAGER_INTERFACE: &str = "org.bluez.AgentManager1";

#[derive(Clone, Copy)]
struct Call {
    method: &'static str,
    action: &'static str,
    capability: Option<&'static str>,
}

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.bluez.Error")]
enum AgentError {
    Rejected(String),
    Canceled(String),
}

struct Agent {
    _owner: String,
    _target: String,
    _name: String,
    _notices: Sender<Notice>,
    _cancel: watch::Sender<bool>,
}

// a failed registration takes the exported agent back down so the
// next pairing can export it again
pub async fn register(
    bus: &Bus,
    request: Registration<'_>,
) -> Result<(), Error> {
    let (cancel, _) = watch::channel(false);
    let agent = Agent {
        _owner: bus.owner.clone(),
        _target: request.device.target.path.clone(),
        _name: request.device.name.clone(),
        _notices: request.notices,
        _cancel: cancel,
    };
    bus.connection
        .object_server()
        .at(PATH, agent)
        .await
        .context(ExportSnafu)?;
    let call = Call {
        method: "RegisterAgent",
        action: "register",
        capability: Some("KeyboardDisplay"),
    };
    let result = _manager(bus, call).await;
    if result.is_err() {
        let _removed = _remove(bus).await;
    }
    result
}

pub struct Registration<'a> {
    pub device: &'a Device,
    pub notices: Sender<Notice>,
}

// the agent is removed even when BlueZ refuses to unregister it
pub async fn unregister(bus: &Bus) -> Result<(), Error> {
    let call = Call {
        method: "UnregisterAgent",
        action: "unregister",
        capability: None,
    };
    let result = _manager(bus, call).await;
    let removed = _remove(bus).await;
    result?;
    removed
}

async fn _manager(bus: &Bus, call: Call) -> Result<(), Error> {
    let Call {
        method,
        action,
        capability,
    } = call;
    let manager = bus
        .proxy(Endpoint {
            path: MANAGER,
            interface: MANAGER_INTERFACE,
        })
        .await?;
    let path = OwnedObjectPath::try_from(PATH).context(PathSnafu)?;
    let sent = match capability {
        Some(capability) => {
            manager
                .call::<_, _, ()>(method, &(path, capability))
                .await
        }
        None => manager.call::<_, _, ()>(method, &(path,)).await,
    };
    sent.context(ManagerSnafu { action })
}

async fn _remove(bus: &Bus) -> Result<(), Error> {
    bus.connection
        .object_server()
        .remove::<Agent, _>(PATH)
        .await
        .context(RemoveSnafu)?;
    Ok(())
}

#[expect(
    clippy::too_many_arguments,
    clippy::needless_pass_by_value,
    reason = "BlueZ fixes Agent1 wire signatures"
)]
#[zbus::interface(name = "org.bluez.Agent1")]
impl Agent {
    #[zbus(name = "RequestPinCode")]
    async fn _request_pin(
        &self,
        device: OwnedObjectPath,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<String, AgentError> {
        self._validate(Identity {
            device: &device,
            header: &header,
        })?;
        let pin = self._ask(Question::Pin).await?;
        if pin.is_empty()
            || pin.len() > 16
            || !pin.bytes().all(|byte| byte.is_ascii_graphic())
        {
            return Err(AgentError::Rejected("invalid PIN".into()));
        }
        Ok(pin)
    }

    #[zbus(name = "RequestPasskey")]
    async fn _request_passkey(
        &self,
        device: OwnedObjectPath,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<u32, AgentError> {
        self._validate(Identity {
            device: &device,
            header: &header,
        })?;
        let answer = self._ask(Question::Passkey).await?;
        _passkey(&answer)
    }

    #[zbus(name = "RequestConfirmation")]
    async fn _confirm(
        &self,
        device: OwnedObjectPath,
        passkey: u32,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), AgentError> {
        self._validate(Identity {
            device: &device,
            header: &header,
        })?;
        self._accept(Question::Confirm(passkey)).await
    }

    #[zbus(name = "RequestAuthorization")]
    async fn _authorize(
        &self,
        device: OwnedObjectPath,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), AgentError> {
        self._validate(Identity {
            device: &device,
            header: &header,
        })?;
        self._accept(Question::Authorize).await
    }

    #[zbus(name = "AuthorizeService")]
    async fn _service(
        &self,
        device: OwnedObjectPath,
        uuid: String,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), AgentError> {
        self._validate(Identity {
            device: &device,
            header: &header,
        })?;
        self._accept(Question::Service(uuid)).await
    }

    #[zbus(name = "DisplayPinCode")]
    fn _display_pin(
        &self,
        device: OwnedObjectPath,
        pin: String,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), AgentError> {
        self._validate(Identity {
            device: &device,
            header: &header,
        })?;
        self._display(pin)
    }

    #[zbus(name = "DisplayPasskey")]
    fn _display_passkey(
        &self,
        device: OwnedObjectPath,
        passkey: u32,
        entered: u16,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), AgentError> {
        self._validate(Identity {
            device: &device,
            header: &header,
        })?;
        self._display(format!("{passkey:06} ({entered}/6 entered)"))
    }

    #[zbus(name = "Cancel")]
    fn _cancel(&self, #[zbus(header)] header: Header<'_>) {
        if self._valid_sender(&header) {
            self._cancel.send_replace(true);
            let _dismissed =
                self._notices.send(Notice::DismissPrompt);
        }
    }

    #[zbus(name = "Release")]
    fn _release(&self, #[zbus(header)] header: Header<'_>) {
        self._cancel(header);
    }
}

#[derive(Clone, Copy)]
struct Identity<'a> {
    device: &'a OwnedObjectPath,
    header: &'a Header<'a>,
}

impl Agent {
    fn _valid_sender(&self, header: &Header<'_>) -> bool {
        header
            .sender()
            .is_some_and(|sender| sender.as_str() == self._owner)
    }

    fn _validate(
        &self,
        identity: Identity<'_>,
    ) -> Result<(), AgentError> {
        if !self._valid_sender(identity.header)
            || identity.device.as_str() != self._target
        {
            return Err(AgentError::Rejected(
                "unexpected pairing request".into(),
            ));
        }
        Ok(())
    }

    async fn _ask(
        &self,
        question: Question,
    ) -> Result<String, AgentError> {
        let mut cancel = self._cancel.subscribe();
        if *cancel.borrow() {
            return Err(_canceled());
        }
        let (reply, answer) = oneshot::channel();
        self._notices
            .send(Notice::Prompt(Prompt {
                name: self._name.clone(),
                question,
                reply: Some(reply),
            }))
            .map_err(|_| _closed())?;
        tokio::select! {
            result = answer => result.map_err(|_| _closed()),
            _ = cancel.changed() => Err(_canceled()),
        }
    }

    async fn _accept(
        &self,
        question: Question,
    ) -> Result<(), AgentError> {
        if self._ask(question).await? == "yes" {
            Ok(())
        } else {
            Err(AgentError::Rejected("pairing rejected".into()))
        }
    }

    fn _display(&self, code: String) -> Result<(), AgentError> {
        self._notices
            .send(Notice::Prompt(Prompt {
                name: self._name.clone(),
                question: Question::Display(code),
                reply: None,
            }))
            .map_err(|_| _closed())
    }
}

fn _closed() -> AgentError {
    AgentError::Canceled("prompt closed".into())
}

fn _canceled() -> AgentError {
    AgentError::Canceled("pairing canceled".into())
}

fn _passkey(answer: &str) -> Result<u32, AgentError> {
    if !answer.is_empty()
        && answer.len() <= 6
        && answer.bytes().all(|b| b.is_ascii_digit())
    {
        return answer.parse().map_err(|_| {
            AgentError::Rejected("invalid passkey".into())
        });
    }
    Err(AgentError::Rejected("enter up to six digits".into()))
}
