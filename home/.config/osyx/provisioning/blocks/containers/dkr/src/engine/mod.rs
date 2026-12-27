use bollard::{
    API_DEFAULT_VERSION, Docker,
    container::LogOutput,
    errors::Error as DockerError,
    models::ContainerTopResponse,
    query_parameters::{InspectNetworkOptions, LogsOptionsBuilder},
};
use error::{
    ConnectSnafu, EndpointSnafu, InspectSnafu, LifecycleSnafu,
    ProcessesSnafu, RenderSnafu,
};
use futures_util::Stream;
use serde_json::to_string_pretty;
use snafu::{ResultExt, ensure};

pub use archive::CopyRequest;
pub use compose::Project;
pub use error::Error;
pub use inventory::{Inventory, Key, Kind, Resource, State, Warning};
pub use removal::{Failure, Plan, Removal, Scope};
pub use shell::Exit;
pub use watch::{Health, Update, Watch};

mod archive;
mod compose;
mod error;
mod inventory;
mod removal;
mod shell;
mod watch;

#[derive(Clone)]
pub struct Engine {
    _docker: Docker,
    _endpoint: String,
}

#[derive(Clone, Copy, Debug)]
pub enum Lifecycle {
    Start,
    Stop,
    Restart,
}

pub struct ContainerLifecycle<'a> {
    pub id: &'a str,
    pub action: Lifecycle,
}

const REQUEST_TIMEOUT: u64 = 30;

const LOG_TAIL: &str = "120";

impl Engine {
    pub async fn connect(endpoint: String) -> Result<Self, Error> {
        ensure!(
            endpoint.starts_with("unix:///"),
            EndpointSnafu { endpoint }
        );
        let docker = Docker::connect_with_unix(
            &endpoint,
            REQUEST_TIMEOUT,
            API_DEFAULT_VERSION,
        )
        .context(ConnectSnafu {
            endpoint: &endpoint,
        })?
        .negotiate_version()
        .await
        .context(ConnectSnafu {
            endpoint: &endpoint,
        })?;
        Ok(Self {
            _docker: docker,
            _endpoint: endpoint,
        })
    }

    pub fn endpoint(&self) -> &str {
        &self._endpoint
    }

    pub async fn inspect(
        &self,
        resource: &Resource,
    ) -> Result<String, Error> {
        let docker = &self._docker;
        let id = resource.id.as_str();
        let inspected = match resource.kind {
            Kind::Container => docker
                .inspect_container(id, None)
                .await
                .map(|value| to_string_pretty(&value)),
            Kind::Image => docker
                .inspect_image(id)
                .await
                .map(|value| to_string_pretty(&value)),
            Kind::Volume => docker
                .inspect_volume(id)
                .await
                .map(|value| to_string_pretty(&value)),
            Kind::Network => docker
                .inspect_network(id, None::<InspectNetworkOptions>)
                .await
                .map(|value| to_string_pretty(&value)),
        };
        let kind = resource.kind;
        inspected
            .context(InspectSnafu { kind, id })?
            .context(RenderSnafu { kind, id })
    }

    pub fn logs(
        &self,
        id: &str,
    ) -> impl Stream<Item = Result<LogOutput, DockerError>> + use<>
    {
        self._docker.logs(
            id,
            Some(
                LogsOptionsBuilder::default()
                    .stdout(true)
                    .stderr(true)
                    .timestamps(true)
                    .tail(LOG_TAIL)
                    .follow(true)
                    .build(),
            ),
        )
    }

    pub async fn processes(
        &self,
        id: &str,
    ) -> Result<ContainerTopResponse, Error> {
        self._docker
            .top_processes(id, None)
            .await
            .context(ProcessesSnafu { id })
    }

    pub async fn lifecycle(
        &self,
        request: ContainerLifecycle<'_>,
    ) -> Result<(), Error> {
        let ContainerLifecycle { id, action } = request;
        let docker = &self._docker;
        let changed = match action {
            Lifecycle::Start => {
                docker.start_container(id, None).await
            }
            Lifecycle::Stop => docker.stop_container(id, None).await,
            Lifecycle::Restart => {
                docker.restart_container(id, None).await
            }
        };
        changed.context(LifecycleSnafu { action, id })
    }
}

impl Lifecycle {
    pub const fn title(self) -> &'static str {
        match self {
            Self::Start => "Start",
            Self::Stop => "Stop",
            Self::Restart => "Restart",
        }
    }

    pub const fn verb(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Stop => "stop",
            Self::Restart => "restart",
        }
    }
}
