use crate::engine::{Engine, Resource};
use logs::Followed;
use std::{collections::VecDeque, iter, time::Duration};
use tokio::{
    sync::mpsc::{self, error::TryRecvError},
    task::JoinHandle,
    time::sleep,
};

mod logs;

pub(super) struct Viewer {
    pub title: String,
    pub lines: VecDeque<String>,
    pub top: Option<usize>,
    pub horizontal: u16,
    _receiver: Option<mpsc::Receiver<Update>>,
    _task: Option<JoinHandle<()>>,
}

#[derive(Clone, Copy)]
pub struct Scroll {
    pub delta: isize,
    pub page: usize,
}

enum Update {
    Append(String),
    Replace(Vec<String>),
}

#[derive(Clone, Copy)]
struct StreamOptions<'a> {
    title: &'a str,
    follow: bool,
}

struct Feed {
    target: Resource,
    events: mpsc::Sender<Update>,
}

struct Drained {
    updates: Vec<Update>,
    ended: bool,
}

const LOG_LINES: usize = 4000;

const LOG_QUEUE: usize = 128;

const PROCESS_REFRESH: Duration = Duration::from_secs(1);

impl Viewer {
    pub fn text(title: impl Into<String>, text: &str) -> Self {
        Self {
            title: title.into(),
            lines: text.lines().map(str::to_owned).collect(),
            top: Some(0),
            horizontal: 0,
            _task: None,
            _receiver: None,
        }
    }

    pub fn logs(engine: Engine, targets: Vec<Resource>) -> Self {
        let options = StreamOptions {
            title: "Logs · following",
            follow: true,
        };
        Self::_stream(options, |events| {
            tokio::spawn(logs::follow_all(
                engine,
                Followed { targets, events },
            ))
        })
    }

    pub fn processes(engine: Engine, container: Resource) -> Self {
        let title = format!("Processes · {}", container.name);
        let options = StreamOptions {
            title: &title,
            follow: false,
        };
        Self::_stream(options, |events| {
            let feed = Feed {
                target: container,
                events,
            };
            tokio::spawn(_processes(engine, feed))
        })
    }

    pub fn tick(&mut self) -> bool {
        let Some(receiver) = &mut self._receiver else {
            return false;
        };
        let Drained { updates, ended } = _drain(receiver);
        let changed = ended || !updates.is_empty();
        for update in updates {
            self._apply(update);
        }
        if ended {
            self._end();
        }
        changed
    }

    pub fn first(&self, page: usize) -> usize {
        let max = self.lines.len().saturating_sub(page);
        self.top.unwrap_or(max).min(max)
    }

    pub fn scroll(&mut self, scroll: Scroll) {
        let Scroll { delta, page } = scroll;
        self.top =
            Some(self.first(page).saturating_add_signed(delta));
    }

    fn _stream(
        options: StreamOptions<'_>,
        task: impl FnOnce(mpsc::Sender<Update>) -> JoinHandle<()>,
    ) -> Self {
        let StreamOptions { title, follow } = options;
        let (sender, receiver) = mpsc::channel(LOG_QUEUE);
        Self {
            title: title.into(),
            lines: VecDeque::new(),
            top: (!follow).then_some(0),
            horizontal: 0,
            _receiver: Some(receiver),
            _task: Some(task(sender)),
        }
    }

    fn _apply(&mut self, update: Update) {
        match update {
            Update::Replace(lines) => self.lines = lines.into(),
            Update::Append(line) => self._append(line),
        }
    }

    fn _append(&mut self, line: String) {
        if self.lines.len() >= LOG_LINES {
            // shifting the top keeps the reader's place as lines rotate
            self.lines.pop_front();
            self.top = self.top.map(|top| top.saturating_sub(1));
        }
        self.lines.push_back(line);
    }

    fn _end(&mut self) {
        self._receiver = None;
        self.title.push_str(" · ended");
    }
}

impl Drop for Viewer {
    fn drop(&mut self) {
        if let Some(task) = &self._task {
            task.abort();
        }
    }
}

async fn _processes(engine: Engine, feed: Feed) {
    let Feed { target, events } = feed;
    loop {
        let listed = engine.processes(&target.id).await;
        let failed = listed.is_err();
        let lines = listed.map_or_else(
            |error| vec![tui::error_chain(&error)],
            |top| {
                top.titles
                    .into_iter()
                    .chain(top.processes.into_iter().flatten())
                    .map(|columns| columns.join("  "))
                    .collect()
            },
        );
        // a closed viewer means nobody's watching, and a failure
        // stays on screen instead of being retried every second
        if events.send(Update::Replace(lines)).await.is_err()
            || failed
        {
            return;
        }
        sleep(PROCESS_REFRESH).await;
    }
}

fn _drain(receiver: &mut mpsc::Receiver<Update>) -> Drained {
    let mut ended = false;
    let updates = iter::from_fn(|| match receiver.try_recv() {
        Ok(update) => Some(update),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => {
            ended = true;
            None
        }
    })
    .take(LOG_QUEUE)
    .collect();
    Drained { updates, ended }
}
