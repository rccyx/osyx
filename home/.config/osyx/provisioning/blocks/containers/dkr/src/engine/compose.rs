use super::{
    Engine, Error,
    error::{
        ComposeChangedSnafu, ComposeConfigSnafu, ComposeFailedSnafu,
        ComposeModelSnafu, ComposeNameSnafu, ComposeRunSnafu,
        ComposeServicesSnafu, WorkingDirectorySnafu,
    },
};
use serde_json::{Map, Value};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    env,
    hash::{DefaultHasher, Hash, Hasher},
    path::PathBuf,
    process::Stdio,
};
use tokio::process::Command;

pub struct Project {
    pub name: String,
    pub directory: PathBuf,
    pub services: Vec<String>,
    _model: u64,
}

const CONFIG: [&str; 3] = ["config", "--format", "json"];

const STEPS: [&[&str]; 2] = [&["pull"], &["up", "-d"]];

impl Engine {
    pub async fn compose_project(&self) -> Result<Project, Error> {
        let output =
            self._compose().args(CONFIG).output().await.context(
                ComposeRunSnafu {
                    step: CONFIG.join(" "),
                },
            )?;
        ensure!(
            output.status.success(),
            ComposeConfigSnafu {
                status: output.status,
                stderr: String::from_utf8_lossy(&output.stderr)
                    .trim(),
            }
        );
        let model: Value = serde_json::from_slice(&output.stdout)
            .context(ComposeModelSnafu)?;
        let name = model
            .get("name")
            .and_then(Value::as_str)
            .context(ComposeNameSnafu)?;
        let services = model
            .get("services")
            .and_then(Value::as_object)
            .context(ComposeServicesSnafu)?;
        let mut fingerprint = DefaultHasher::new();
        model.hash(&mut fingerprint);
        Ok(Project {
            name: name.into(),
            directory: env::current_dir()
                .context(WorkingDirectorySnafu)?,
            services: _services(services),
            _model: fingerprint.finish(),
        })
    }

    pub async fn compose_update(
        &self,
        project: &Project,
    ) -> Result<(), Error> {
        for args in STEPS {
            let current = self.compose_project().await?;
            ensure!(
                current._model == project._model
                    && current.directory == project.directory,
                ComposeChangedSnafu
            );
            let step = args.join(" ");
            let status = self
                ._compose()
                .current_dir(&project.directory)
                .args(["--project-name", &project.name])
                .args(args)
                .stdin(Stdio::null())
                .status()
                .await
                .context(ComposeRunSnafu { step: &step })?;
            ensure!(
                status.success(),
                ComposeFailedSnafu { step, status }
            );
        }
        Ok(())
    }

    fn _compose(&self) -> Command {
        let mut command = Command::new("docker");
        command
            .env_remove("DOCKER_CONTEXT")
            .env_remove("DOCKER_HOST")
            .args(["--host", self.endpoint(), "compose"])
            .kill_on_drop(true);
        command
    }
}

fn _services(services: &Map<String, Value>) -> Vec<String> {
    services
        .iter()
        .map(|(service, config)| {
            config.get("image").and_then(Value::as_str).map_or_else(
                || service.clone(),
                |image| format!("{service}  {image}"),
            )
        })
        .collect()
}
