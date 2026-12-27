use super::{Engine, Kind, Resource};
use bollard::{
    Docker,
    container::AttachContainerResults,
    errors::Error::DockerResponseServerError,
    exec::{
        CreateExecOptions, ResizeExecOptions, StartExecOptions,
        StartExecResults,
    },
    models::ContainerCreateBody,
    query_parameters::{
        AttachContainerOptionsBuilder,
        ContainerArchiveInfoOptionsBuilder,
        RemoveContainerOptionsBuilder,
        ResizeContainerTTYOptionsBuilder,
    },
};
use error::{
    AttachSnafu, CleanupSnafu, CreateExecSnafu, DetachedSnafu,
    InspectContainerSnafu, InspectExecSnafu, LookupSnafu,
    MissingSnafu, StartExecSnafu, StartSnafu, TemporarySnafu,
    UnsupportedSnafu,
};
use ratatui::layout::Size;
use snafu::{IntoError, OptionExt, ResultExt};
use std::env;
use terminal::{Relay, ShellTerminal};

pub use error::Error;

mod error;
mod terminal;

#[derive(Clone, Copy)]
pub enum Exit {
    Detached,
    Closed(Option<i64>),
}

struct Temporary<'a> {
    image: &'a str,
    shell: &'a str,
}

struct Session<'a, T> {
    id: &'a str,
    result: Result<T, Error>,
}

const SHELLS: [&str; 3] = ["bash", "sh", "ash"];

const DIRECTORIES: [&str; 2] = ["/bin", "/usr/bin"];

const PROBE: &str = "sh";

impl Engine {
    pub async fn shell(
        &self,
        resource: &Resource,
    ) -> Result<Exit, super::Error> {
        let exit = match resource.kind {
            Kind::Container => self._exec(&resource.id).await?,
            Kind::Image => self._run_image(&resource.id).await?,
            kind @ (Kind::Volume | Kind::Network) => {
                return Err(UnsupportedSnafu { kind }.build().into());
            }
        };
        Ok(exit)
    }

    async fn _exec(&self, id: &str) -> Result<Exit, Error> {
        let shell = _find_shell(&self._docker, id).await?.context(
            MissingSnafu {
                target: format!("container {id}"),
            },
        )?;
        let docker = &self._docker;
        let exec = docker
            .create_exec(id, _exec_options(shell))
            .await
            .context(CreateExecSnafu { id })?;
        let terminal = ShellTerminal::open()?;
        let started = docker
            .start_exec(
                &exec.id,
                Some(StartExecOptions {
                    tty: true,
                    ..Default::default()
                }),
            )
            .await
            .context(StartExecSnafu { id })?;
        let StartExecResults::Attached { input, output } = started
        else {
            return DetachedSnafu { id }.fail();
        };
        terminal
            .relay(Relay {
                input,
                output,
                resize: |Size { width, height }| {
                    docker.resize_exec(
                        &exec.id,
                        ResizeExecOptions { height, width },
                    )
                },
            })
            .await?;
        let status = docker
            .inspect_exec(&exec.id)
            .await
            .context(InspectExecSnafu { id })?;
        if status.running == Some(true) {
            return Ok(Exit::Detached);
        }
        Ok(Exit::Closed(status.exit_code))
    }

    // docker only reports a missing entrypoint as free text, so an
    // unstarted probe container gets searched like a live one instead
    async fn _run_image(&self, image: &str) -> Result<Exit, Error> {
        let probe = self
            ._create(Temporary {
                image,
                shell: PROBE,
            })
            .await?;
        let result = _find_shell(&self._docker, &probe).await;
        let shell = self
            ._cleanup(Session { id: &probe, result })
            .await?
            .context(MissingSnafu {
                target: format!("image {image}"),
            })?;
        let id = self
            ._create(Temporary {
                image,
                shell: &shell,
            })
            .await?;
        let result = self._attach_image(&id).await;
        self._cleanup(Session { id: &id, result }).await
    }

    async fn _create(
        &self,
        temporary: Temporary<'_>,
    ) -> Result<String, Error> {
        let Temporary { image, shell } = temporary;
        let body = ContainerCreateBody {
            image: Some(image.into()),
            entrypoint: Some(vec![shell.into()]),
            cmd: Some(vec!["-i".into()]),
            env: Some(vec![_term()]),
            tty: Some(true),
            attach_stdin: Some(true),
            attach_stdout: Some(true),
            attach_stderr: Some(true),
            open_stdin: Some(true),
            stdin_once: Some(true),
            ..Default::default()
        };
        let created = self
            ._docker
            .create_container(None, body)
            .await
            .context(TemporarySnafu { image })?;
        Ok(created.id)
    }

    async fn _cleanup<T>(
        &self,
        session: Session<'_, T>,
    ) -> Result<T, Error> {
        let Session { id, result } = session;
        let options = RemoveContainerOptionsBuilder::default()
            .force(true)
            .v(true)
            .build();
        let removed =
            self._docker.remove_container(id, Some(options)).await;
        match removed {
            Ok(()) => result,
            Err(source) => Err(CleanupSnafu {
                id,
                session: result.err().map(Box::new),
            }
            .into_error(source)),
        }
    }

    async fn _attach_image(&self, id: &str) -> Result<Exit, Error> {
        let docker = &self._docker;
        let terminal = ShellTerminal::open()?;
        let options = AttachContainerOptionsBuilder::default()
            .stream(true)
            .stdin(true)
            .stdout(true)
            .stderr(true)
            .build();
        let AttachContainerResults { input, output } = docker
            .attach_container(id, Some(options))
            .await
            .context(AttachSnafu { id })?;
        docker
            .start_container(id, None)
            .await
            .context(StartSnafu { id })?;
        terminal
            .relay(Relay {
                input,
                output,
                resize: |Size { width, height }| {
                    docker.resize_container_tty(
                        id,
                        ResizeContainerTTYOptionsBuilder::default()
                            .h(i32::from(height))
                            .w(i32::from(width))
                            .build(),
                    )
                },
            })
            .await?;
        let state = docker
            .inspect_container(id, None)
            .await
            .context(InspectContainerSnafu { id })?
            .state;
        Ok(Exit::Closed(state.and_then(|state| state.exit_code)))
    }
}

async fn _find_shell(
    docker: &Docker,
    id: &str,
) -> Result<Option<String>, Error> {
    for path in _candidates() {
        let options = ContainerArchiveInfoOptionsBuilder::default()
            .path(&path)
            .build();
        let found = docker
            .get_container_archive_info(id, Some(options))
            .await;
        // a 404 only means this candidate path isn't there
        let missing = matches!(
            &found,
            Err(DockerResponseServerError {
                status_code: 404,
                ..
            })
        );
        if !missing {
            found.context(LookupSnafu { id, path: &path })?;
            return Ok(Some(path));
        }
    }
    Ok(None)
}

fn _candidates() -> impl Iterator<Item = String> {
    SHELLS.into_iter().flat_map(|name| {
        DIRECTORIES.map(|directory| format!("{directory}/{name}"))
    })
}

fn _exec_options(shell: String) -> CreateExecOptions<String> {
    CreateExecOptions {
        cmd: Some(vec![shell, "-i".into()]),
        env: Some(vec![_term()]),
        attach_stdin: Some(true),
        attach_stdout: Some(true),
        attach_stderr: Some(true),
        tty: Some(true),
        ..Default::default()
    }
}

// an unset or non-UTF-8 TERM still deserves a usable shell
fn _term() -> String {
    let term = env::var("TERM").unwrap_or_else(|_| "xterm".into());
    format!("TERM={term}")
}
