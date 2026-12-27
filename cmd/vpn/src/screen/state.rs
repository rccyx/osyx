use super::{
    form::Form,
    worker::{self, Completion, Job},
};
use crate::{profile::Name, tunnel::Status};
use ratatui::widgets::ListState;
use snafu::CleanedErrorText;
use std::{
    collections::VecDeque,
    error::Error,
    thread::JoinHandle,
    time::{Duration, Instant},
};

pub(super) enum Message {
    Info(String),
    Error(String),
}

pub(super) struct Entry {
    pub elapsed: Duration,
    pub text: String,
    pub error: bool,
}

pub(super) struct Task {
    pub handle: JoinHandle<Completion>,
    pub label: String,
}

pub(super) struct Details {
    pub name: Name,
    pub lines: Vec<String>,
}

pub(super) struct State {
    pub profiles: Vec<Name>,
    pub initialized: bool,
    pub selection: ListState,
    pub status: Option<Status>,
    pub status_error: Option<String>,
    pub updated: Option<Instant>,
    pub activity: VecDeque<Entry>,
    pub details: Option<Details>,
    pub form: Option<Form>,
    pub task: Option<Task>,
    pub last_poll: Instant,
    pub polling: bool,
    pub scroll: u16,
    pub details_scroll: u16,
    pub details_focused: bool,
    _started: Instant,
}

const ACTIVITY_LIMIT: usize = 100;

// one line per link in the chain, outermost first
pub(super) fn describe(error: &dyn Error) -> String {
    CleanedErrorText::new(error)
        .map(|(_, text, _)| text)
        .collect::<Vec<_>>()
        .join("\n  ")
}

impl State {
    pub fn new() -> Self {
        Self {
            profiles: Vec::new(),
            initialized: true,
            selection: ListState::default(),
            status: None,
            status_error: None,
            updated: None,
            activity: VecDeque::new(),
            details: None,
            form: None,
            task: None,
            last_poll: Instant::now(),
            polling: false,
            scroll: 0,
            details_scroll: 0,
            details_focused: false,
            _started: Instant::now(),
        }
    }

    pub fn selected(&self) -> Option<&Name> {
        self.selection
            .selected()
            .and_then(|index| self.profiles.get(index))
    }

    pub fn navigate(&mut self, forward: bool) {
        if self.details_focused {
            self.details_scroll =
                _scroll(self.details_scroll, forward);
            return;
        }
        ::tui::navigate(
            &mut self.selection,
            ::tui::Movement {
                count: self.profiles.len(),
                forward,
                wrap: true,
            },
        );
        self.details_scroll = 0;
    }

    pub fn due(&self, interval: Duration) -> bool {
        self.polling
            && self.task.is_none()
            && self.form.is_none()
            && self.last_poll.elapsed() >= interval
    }

    pub fn start(&mut self, job: Job) {
        self.task = Some(Task {
            label: job.label(),
            handle: worker::start(job),
        });
        self.last_poll = Instant::now();
    }

    pub fn log(&mut self, message: Message) {
        let (mut text, error) = match message {
            Message::Info(text) => (text, false),
            Message::Error(text) => (text, true),
        };
        text.retain(|ch| !ch.is_control() || ch == '\n');
        let repeated = self.activity.front().is_some_and(|entry| {
            entry.text == text && entry.error == error
        });
        if repeated {
            return;
        }
        self.activity.push_front(Entry {
            elapsed: self._started.elapsed(),
            text,
            error,
        });
        self.activity.truncate(ACTIVITY_LIMIT);
        self.scroll = 0;
    }

    pub fn fail(&mut self, error: &dyn Error) {
        let message = describe(error);
        if let Some(form) = &mut self.form {
            form.error = Some(message.clone());
        }
        self.log(Message::Error(message));
    }

    pub fn paste(&mut self, text: &str) {
        if let Some(form) = &mut self.form {
            form.paste(text);
        }
    }

    pub fn show_details(&mut self, details: Details) {
        self.details = Some(details);
        self.details_scroll = 0;
        self.details_focused = true;
    }

    pub fn finish(&mut self) {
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
        if let Ok(completion) = task.handle.join() {
            self._complete(completion);
        } else {
            self.polling = false;
            self.log(Message::Error(format!(
                "{} crashed",
                task.label
            )));
        }
        self.last_poll = Instant::now();
    }

    pub fn observe(&mut self, status: Result<Status, String>) {
        let message = match status {
            Ok(status) => {
                self.status = Some(status);
                self.status_error = None;
                self.updated = Some(Instant::now());
                self.polling = true;
                return;
            }
            Err(message) => message,
        };
        if self.status_error.as_ref() != Some(&message) {
            self.log(Message::Error(message.clone()));
        }
        self.status_error = Some(message);
        self.polling = false;
    }

    pub fn load_profiles(
        &mut self,
        profiles: Result<Option<Vec<Name>>, String>,
    ) {
        match profiles {
            Ok(Some(profiles)) => {
                self.initialized = true;
                self._replace_profiles(profiles);
            }
            Ok(None) => {
                self.initialized = false;
                self._replace_profiles(Vec::new());
            }
            Err(message) => {
                self.log(Message::Error(format!(
                    "Profiles: {message}"
                )));
            }
        }
    }

    fn _complete(&mut self, completion: Completion) {
        match completion.operation {
            Ok(Some(outcome)) => {
                self.log(Message::Info(outcome.to_string()));
            }
            Ok(None) => {}
            Err(message) => self.log(Message::Error(message)),
        }
        self.observe(completion.status);
        self.load_profiles(completion.profiles);
    }

    fn _replace_profiles(&mut self, profiles: Vec<Name>) {
        let selected = self.selected().cloned();
        let index = self.selection.selected().unwrap_or(0);
        self.profiles = profiles;
        let selection = selected
            .and_then(|name| {
                self.profiles
                    .iter()
                    .position(|profile| *profile == name)
            })
            .or_else(|| {
                let last = self.profiles.len().checked_sub(1)?;
                Some(index.min(last))
            });
        self.selection.select(selection);
        let stale = self.details.as_ref().is_some_and(|details| {
            !self.profiles.contains(&details.name)
        });
        if stale {
            self.details = None;
        }
    }
}

const fn _scroll(offset: u16, forward: bool) -> u16 {
    if forward {
        offset.saturating_add(1)
    } else {
        offset.saturating_sub(1)
    }
}
