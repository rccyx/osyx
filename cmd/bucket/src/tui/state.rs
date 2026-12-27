use super::{
    Error,
    browser::{self, Browser},
    error::{BusySnafu, WorkdirSnafu, WorkerSnafu},
    worker::{Outcome, Task},
};
use crate::{
    remote::{self, Deletion, Listing, Location, Page, Remote},
    transfer::Plan,
};
use snafu::{ResultExt, ensure};
use std::path::{Path, PathBuf};
use tokio::task::JoinHandle;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Side {
    Local,
    Remote,
}

#[derive(Clone, Copy)]
pub(super) enum Input {
    Filter,
    Location,
    Folder,
    Bucket,
}

pub(super) enum Popup {
    Text(String),
    Review { plan: Plan, overwrite: bool },
    Delete { plan: Deletion, value: String },
    Input { kind: Input, value: String },
}

#[derive(Default)]
pub(super) struct Panes {
    pub local: Browser,
    pub remote: Browser,
}

pub(super) struct State {
    pub remote: Remote,
    pub root: PathBuf,
    pub location: Location,
    pub panes: Panes,
    pub active: Side,
    pub next: Option<String>,
    pub listing: Option<JoinHandle<Result<Page, remote::Error>>>,
    pub operation: Option<JoinHandle<Result<Outcome, Error>>>,
    pub task: Option<Task>,
    pub finished: Option<String>,
    pub popup: Option<Popup>,
    pub scroll: u16,
    pub message: String,
    pub error: bool,
    pub quitting: bool,
}

impl Side {
    pub const fn other(self) -> Self {
        match self {
            Self::Local => Self::Remote,
            Self::Remote => Self::Local,
        }
    }
}

impl State {
    pub fn new(
        remote: Remote,
        bucket: Option<String>,
    ) -> Result<Self, Error> {
        let root = std::env::current_dir()
            .context(WorkdirSnafu)?
            .canonicalize()
            .context(WorkdirSnafu)?;
        let rows = browser::local(&root)?;
        let mut state = Self {
            remote,
            root,
            location: Location {
                bucket: bucket.unwrap_or_default(),
                key: String::new(),
            },
            panes: Panes::default(),
            active: Side::Local,
            next: None,
            listing: None,
            operation: None,
            task: None,
            finished: None,
            popup: None,
            scroll: 0,
            message: String::new(),
            error: false,
            quitting: false,
        };
        state.panes.local.replace(rows);
        state.load(false);
        Ok(state)
    }

    pub const fn pane(&self) -> &Browser {
        match self.active {
            Side::Local => &self.panes.local,
            Side::Remote => &self.panes.remote,
        }
    }

    pub const fn pane_mut(&mut self) -> &mut Browser {
        match self.active {
            Side::Local => &mut self.panes.local,
            Side::Remote => &mut self.panes.remote,
        }
    }

    pub const fn busy(&self) -> bool {
        self.operation.is_some()
    }

    pub fn load(&mut self, more: bool) {
        if let Some(task) = self.listing.take() {
            task.abort();
        }
        let token = if more {
            self.next.clone()
        } else {
            self.next = None;
            self.panes.remote.replace(Vec::new());
            None
        };
        let remote = self.remote.clone();
        let location = self.location.clone();
        self.listing = Some(tokio::spawn(async move {
            remote
                .page(Listing {
                    location: &location,
                    token,
                })
                .await
        }));
    }

    pub fn local(&mut self, root: &Path) -> Result<(), Error> {
        let root = browser::directory(root)?;
        let rows = browser::local(&root)?;
        self.root = root;
        self.panes.local.replace(rows);
        Ok(())
    }

    pub fn start(
        &mut self,
        future: impl Future<Output = Result<Outcome, Error>>
        + Send
        + 'static,
    ) -> Result<(), Error> {
        ensure!(!self.busy(), BusySnafu);
        self.error = false;
        self.message = "Working…".into();
        self.operation = Some(tokio::spawn(future));
        Ok(())
    }

    pub async fn tick(&mut self) {
        self._listing().await;
        self._operation().await;
        self._transfer().await;
    }

    pub fn fail(&mut self, message: String) {
        self.message = message;
        self.error = true;
    }

    async fn _listing(&mut self) {
        let Some(task) = _finished(&mut self.listing) else {
            return;
        };
        let listed = task
            .await
            .context(WorkerSnafu { task: "listing" })
            .and_then(|listed| listed.map_err(Error::from));
        match listed {
            Ok(page) => self._page(page),
            Err(error) => self.fail(tui::error_chain(&error)),
        }
    }

    async fn _operation(&mut self) {
        let Some(task) = _finished(&mut self.operation) else {
            return;
        };
        match task.await.context(WorkerSnafu { task: "operation" }) {
            Ok(Ok(outcome)) => self._outcome(outcome),
            Ok(Err(error)) | Err(error) => {
                self.fail(tui::error_chain(&error));
            }
        }
    }

    async fn _transfer(&mut self) {
        if !self
            .task
            .as_ref()
            .is_some_and(|task| task.handle.is_finished())
        {
            return;
        }
        let Some(task) = self.task.take() else {
            return;
        };
        let moved = task
            .handle
            .await
            .context(WorkerSnafu { task: "transfer" })
            .and_then(|moved| moved.map_err(Error::from));
        match moved {
            Ok(()) => {
                self.error = false;
                self.message = "Transfer complete".into();
            }
            Err(error) => self.fail(tui::error_chain(&error)),
        }
        self.finished = Some(self.message.clone());
        self.load(false);
        if let Err(error) = self.local(&self.root.clone()) {
            self.fail(tui::error_chain(&error));
        }
    }

    fn _page(&mut self, page: Page) {
        let remote = &mut self.panes.remote;
        remote.rows.extend(page.entries);
        self.next = page.next;
        if remote.selection.selected().is_none()
            && !remote.rows.is_empty()
        {
            remote.selection.select(Some(0));
        }
    }

    fn _outcome(&mut self, outcome: Outcome) {
        self.message.clear();
        self.scroll = 0;
        self.popup = match outcome {
            Outcome::Review(plan) => Some(Popup::Review {
                plan,
                overwrite: false,
            }),
            Outcome::Delete(plan) => Some(Popup::Delete {
                plan,
                value: String::new(),
            }),
            Outcome::Details(text) => Some(Popup::Text(text)),
            Outcome::Message(text) => {
                self.message = text;
                self.load(false);
                None
            }
        };
    }
}

fn _finished<T>(
    slot: &mut Option<JoinHandle<T>>,
) -> Option<JoinHandle<T>> {
    if slot.as_ref().is_some_and(JoinHandle::is_finished) {
        return slot.take();
    }
    None
}
