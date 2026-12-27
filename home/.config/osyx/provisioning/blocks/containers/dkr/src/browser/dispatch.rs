use super::{
    Action, Console, ShellTarget,
    error::Error,
    work::{Work, WorkResult},
};
use crate::engine::{
    self, ContainerLifecycle, Engine, Exit, Lifecycle, Project,
};
use tokio::{runtime::Handle, task::block_in_place};
use tui::Session;

impl Console<'_> {
    pub(super) fn dispatch(
        &mut self,
        action: Action,
    ) -> Result<(), Error> {
        match action {
            Action::Shell(target) => {
                let shell = _shell(self.engine.clone(), target);
                let exit = _suspend(self.session, shell)?;
                self.browser.notice = _exit(exit);
            }
            Action::Compose(project) => {
                let update = _compose(self.engine.clone(), project);
                let name = _suspend(self.session, update)?;
                self.browser.notice =
                    format!("Updated Compose project {name}");
            }
            Action::Quit | Action::Refresh => (),
            action => {
                let engine = self.engine.clone();
                self.browser.work = _background(engine, action);
            }
        }
        Ok(())
    }
}

fn _background(engine: Engine, action: Action) -> Option<Work> {
    let work = match action {
        Action::ComposePreview => {
            Work::start("Compose", async move {
                engine
                    .compose_project()
                    .await
                    .map(WorkResult::Compose)
            })
        }
        Action::Inspect(resource) => {
            Work::start("Inspect", async move {
                engine
                    .inspect(&resource)
                    .await
                    .map(WorkResult::Inspect)
            })
        }
        Action::Lifecycle { resource, action } => {
            Work::start(action.title(), async move {
                let request = ContainerLifecycle {
                    id: &resource.id,
                    action,
                };
                engine.lifecycle(request).await?;
                let name = resource.name;
                Ok(WorkResult::Lifecycle { action, name })
            })
        }
        Action::Copy(request) => Work::start("Copy", async move {
            engine.copy_out(request).await.map(WorkResult::Copied)
        }),
        Action::Remove(plan) => {
            Work::start(plan.title(), async move {
                Ok(WorkResult::Removal(engine.remove(plan).await))
            })
        }
        Action::Quit
        | Action::Refresh
        | Action::Shell(_)
        | Action::Compose(_) => return None,
    };
    Some(work)
}

async fn _shell(
    engine: Engine,
    target: ShellTarget,
) -> Result<Exit, engine::Error> {
    let ShellTarget { resource, start } = target;
    if start {
        let request = ContainerLifecycle {
            id: &resource.id,
            action: Lifecycle::Start,
        };
        engine.lifecycle(request).await?;
    }
    engine.shell(&resource).await
}

async fn _compose(
    engine: Engine,
    project: Project,
) -> Result<String, engine::Error> {
    engine.compose_update(&project).await?;
    Ok(project.name)
}

// the shell and compose output own the terminal while they run
fn _suspend<T>(
    session: &mut Session,
    operation: impl Future<Output = Result<T, engine::Error>>,
) -> Result<T, Error> {
    block_in_place(|| {
        session.suspend(|| {
            Handle::current().block_on(operation).map_err(Error::from)
        })
    })
}

fn _exit(exit: Exit) -> String {
    match exit {
        Exit::Detached => "Detached from shell".into(),
        Exit::Closed(Some(code)) => {
            format!("Shell exited with status {code}")
        }
        Exit::Closed(None) => {
            "Shell closed · exit status unavailable".into()
        }
    }
}
