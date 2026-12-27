use super::{
    Action, Modal, Review, Viewer,
    error::{Error, TaskSnafu},
};
use crate::engine::{self, Failure, Lifecycle, Project, Removal};
use snafu::ResultExt;
use std::{iter, path::PathBuf};
use tokio::task::JoinHandle;

pub(super) struct Work {
    pub(super) title: &'static str,
    _task: JoinHandle<Result<WorkResult, engine::Error>>,
}

pub(super) enum WorkResult {
    Inspect(String),
    Lifecycle { action: Lifecycle, name: String },
    Copied(PathBuf),
    Removal(Removal),
    Compose(Project),
}

pub(super) fn finish(
    title: &'static str,
    result: Result<WorkResult, Error>,
) -> Modal {
    let text = match result {
        Ok(WorkResult::Compose(project)) => return _compose(project),
        Ok(WorkResult::Inspect(json)) => json,
        Ok(WorkResult::Lifecycle { action, name }) => {
            format!("{} · {name}", action.title())
        }
        Ok(WorkResult::Copied(path)) => {
            format!("Copied to {}", path.display())
        }
        Ok(WorkResult::Removal(removal)) => _removal(&removal),
        Err(error) => {
            let text = tui::error_chain(&error);
            return Modal::View(Viewer::text("Error", &text));
        }
    };
    Modal::View(Viewer::text(title, &text))
}

impl Work {
    pub(super) fn start(
        title: &'static str,
        task: impl Future<Output = Result<WorkResult, engine::Error>>
        + Send
        + 'static,
    ) -> Self {
        Self {
            title,
            _task: tokio::spawn(task),
        }
    }

    pub(super) fn is_finished(&self) -> bool {
        self._task.is_finished()
    }

    pub(super) async fn wait(self) -> Result<WorkResult, Error> {
        let title = self.title;
        Ok(self._task.await.context(TaskSnafu { title })??)
    }
}

fn _compose(project: Project) -> Modal {
    let body = format!(
        "{}\n{}\n\n{}",
        project.name,
        project.directory.display(),
        project.services.join("\n")
    );
    Modal::Review(Review::new(
        Viewer::text("Update Compose", &body),
        Action::Compose(project),
    ))
}

fn _removal(removal: &Removal) -> String {
    let total =
        removal.removed.saturating_add(removal.failures.len());
    let summary =
        format!("Removed {} of {total} targets", removal.removed);
    let failures = removal.failures.iter().map(|failure| {
        let Failure { target, error } = failure;
        format!("{}\n  {}", target.review(), tui::error_chain(error))
    });
    iter::once(summary)
        .chain(failures)
        .collect::<Vec<_>>()
        .join("\n\n")
}
