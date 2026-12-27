use super::{
    error::{Error, PaneSnafu, UnresolvedSnafu, UnselectedSnafu},
    pane::Pane,
    worker::Task,
};
use crate::transfer::{Operation, Plan, Progress, Request};
use ratatui::widgets::ListState;
use snafu::{OptionExt, ensure};
use std::path::{Path, PathBuf};
use tui::Marks;

pub(super) struct Review {
    pub plan: Plan,
    pub selection: ListState,
}

pub(super) struct State {
    pub operation: Operation,
    pub panes: Vec<Pane>,
    pub active: usize,
    pub marked: Marks<PathBuf>,
    pub target: Option<PathBuf>,
    pub review: Option<Review>,
    pub task: Option<Task>,
    pub progress: Option<Progress>,
    pub help: bool,
    pub message: String,
    pub error: bool,
}

impl State {
    pub fn pane(&self) -> Option<&Pane> {
        self.panes.get(self.active)
    }

    pub fn pane_mut(&mut self) -> Option<&mut Pane> {
        self.panes.get_mut(self.active)
    }

    pub fn destination(&self) -> Option<&Path> {
        self.target.as_deref().or_else(|| {
            self.panes.get(1).map(|pane| pane.root.as_path())
        })
    }

    pub fn mark(&mut self) {
        let Some(path) = self
            .pane()
            .and_then(Pane::selected)
            .map(|node| node.path.clone())
        else {
            return;
        };
        if self.active == 0 {
            self.marked.toggle(path);
        } else {
            self.target =
                (self.target.as_ref() != Some(&path)).then_some(path);
        }
    }

    pub fn review(&mut self) -> Result<(), Error> {
        let removing = self.operation == Operation::Remove;

        let selected = self
            .panes
            .first()
            .and_then(Pane::selected)
            .map(|node| &node.path);

        let mut sources = self.marked.picks(selected);

        let hint = if removing {
            "select an entry or mark entries with Space first"
        } else {
            "select a source entry"
        };

        ensure!(!sources.is_empty(), UnselectedSnafu { hint });
        sources.sort_unstable();

        let destination = if removing {
            None
        } else {
            Some(self.destination().context(PaneSnafu)?.to_path_buf())
        };

        let plan = Plan::prepare(Request {
            operation: self.operation,
            sources,
            destination,
        })?;

        self.review = Some(Review {
            plan,
            selection: ListState::default().with_selected(Some(0)),
        });

        Ok(())
    }

    pub fn apply(&mut self) -> Result<(), Error> {
        let Some(review) =
            self.review.take_if(|review| review.plan.resolved())
        else {
            return UnresolvedSnafu.fail();
        };
        self._start(Task::start(review.plan));
        Ok(())
    }

    pub fn tick(&mut self) {
        let failures: Vec<_> =
            self.panes.iter_mut().filter_map(Pane::tick).collect();

        if let Some(failure) = failures.last() {
            self.fail(failure);
        }

        let Some(task) = &mut self.task else {
            return;
        };

        if let Some(progress) = task.progress.try_iter().last() {
            self.progress = Some(progress);
        }

        if let Some(outcome) = task.finish() {
            self._finish(outcome);
        }
    }

    pub fn fail(&mut self, error: &dyn std::error::Error) {
        self.message = tui::error_chain(error);
        self.error = true;
    }

    fn _finish(&mut self, outcome: Result<usize, Error>) {
        self.task = None;
        self.marked.clear();

        match outcome {
            Ok(count) => {
                let label = self.operation.label();
                self.message =
                    format!("{label} completed · {count} entries");
                self.error = false;
            }
            Err(error) => self.fail(&error),
        }

        let failures: Vec<_> = self
            .panes
            .iter_mut()
            .filter_map(|pane| pane.reload().err())
            .collect();

        if let Some(failure) = failures.last() {
            self.fail(failure);
        }
    }

    fn _start(&mut self, task: Task) {
        self.progress = None;
        self.task = Some(task);
        self.message = format!("{} running…", self.operation.label());
        self.error = false;
    }
}
