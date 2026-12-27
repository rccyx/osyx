use super::{
    error::Error,
    jobs::{Report, Request},
};
use crate::{
    finger::{Digit, FINGERS, Finger, Hand},
    reader::{self, Progress, Reader, Task},
};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

#[cfg(test)]
#[path = "../../tests/unit/state.rs"]
mod tests;

pub(super) enum Action {
    Continue,
    Exit,
    Reload,
    Work(Request),
}

#[derive(Default)]
pub(super) struct State {
    pub auth: bool,
    pub readers: Vec<Reader>,
    pub device: usize,
    pub selected: usize,
    pub queue: tui::Marks<Finger>,
    pub review: Option<Finger>,
    pub progress: Option<Progress>,
    pub status: String,
    pub error: bool,
}

pub(super) struct Notice {
    pub text: String,
    pub error: bool,
}

impl State {
    pub(super) fn reader(&self) -> Option<&Reader> {
        self.readers.get(self.device)
    }

    pub(super) fn finger(&self) -> Finger {
        FINGERS.get(self.selected).copied().unwrap_or(Finger {
            hand: Hand::Left,
            digit: Digit::Little,
        })
    }

    pub(super) fn enrolled(&self, finger: Finger) -> Option<bool> {
        self.reader()?
            .enrolled
            .as_ref()
            .ok()
            .map(|enrolled| enrolled.contains(&finger))
    }

    pub(super) fn select(&mut self, finger: Finger) {
        if self.review.is_none()
            && let Some(index) = FINGERS
                .iter()
                .position(|candidate| *candidate == finger)
        {
            self.selected = index;
        }
    }

    pub(super) fn receive(&mut self, report: Result<Report, Error>) {
        self.progress = None;
        self.status.clear();
        self.error = false;
        let report = match report {
            Ok(report) => report,
            Err(error) => return self._fail(&error),
        };
        match report.outcome {
            Some(Ok(outcome)) => self.status = outcome.to_string(),
            Some(Err(error)) => self._fail(&error),
            None => {}
        }
        self._refresh(report.readers);
    }

    pub(super) fn key(&mut self, key: KeyEvent) -> Action {
        if tui::is_interrupt(key) || key.code == KeyCode::Char('q') {
            return Action::Exit;
        }
        if self.review.is_some() {
            return self._confirm(key.code);
        }
        if key.code == KeyCode::Tab {
            self.auth = !self.auth;
            return Action::Continue;
        }
        if self.auth {
            self.auth = key.code != KeyCode::Esc;
            return Action::Continue;
        }
        self._fingers(key.code)
    }

    pub(super) fn message(&mut self, notice: Notice) {
        let Notice { text, error } = notice;
        self.status = text;
        self.error = error;
    }

    fn _fail(&mut self, error: &dyn std::error::Error) {
        self.message(Notice {
            text: tui::error_chain(error),
            error: true,
        });
    }

    fn _refresh(
        &mut self,
        readers: Result<Vec<Reader>, reader::Error>,
    ) {
        let readers = match readers {
            Ok(readers) => readers,
            Err(error) => return self._lose(&error),
        };
        let path = self.reader().map(|reader| &reader.path);
        self.device = path
            .and_then(|path| {
                readers.iter().position(|reader| reader.path == *path)
            })
            .unwrap_or_default();
        self.readers = readers;
    }

    // keeps the outcome of the job that just ran visible next to the
    // discovery failure
    fn _lose(&mut self, error: &reader::Error) {
        self.readers.clear();
        self.device = 0;
        let chain = tui::error_chain(error);
        let text = if self.status.is_empty() {
            chain
        } else {
            format!("{} · {chain}", self.status)
        };
        self.message(Notice { text, error: true });
    }

    fn _fingers(&mut self, key: KeyCode) -> Action {
        let finger = self.finger();
        match key {
            KeyCode::Esc => Action::Exit,
            KeyCode::Char('r') => Action::Reload,
            KeyCode::Char('v') => self._verify(Some(finger)),
            KeyCode::Char('a') => self._verify(None),
            KeyCode::Enter => self._enroll(),
            _ => {
                self._navigate(key);
                Action::Continue
            }
        }
    }

    fn _navigate(&mut self, key: KeyCode) {
        let finger = self.finger();
        match key {
            KeyCode::Left | KeyCode::Char('h') => {
                self.selected = self.selected.saturating_sub(1);
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.selected = self
                    .selected
                    .saturating_add(1)
                    .min(FINGERS.len().saturating_sub(1));
            }
            KeyCode::Char('[') => {
                self._switch(self.device.saturating_sub(1));
            }
            KeyCode::Char(']') => {
                self._switch(self.device.saturating_add(1));
            }
            KeyCode::Char(' ')
                if self.enrolled(finger) == Some(false) =>
            {
                self.queue.toggle(finger);
            }
            KeyCode::Delete | KeyCode::Backspace => {
                self._review_removal(finger);
            }
            _ => {}
        }
    }

    fn _review_removal(&mut self, finger: Finger) {
        let text = match self.enrolled(finger) {
            Some(true) => {
                self.review = Some(finger);
                return;
            }
            Some(false) => format!(
                "{finger} is empty. \
                 Select an enrolled finger (●) to remove."
            ),
            None => "Enrolled fingers are unavailable. \
                     Press r to refresh."
                .into(),
        };
        self.message(Notice { text, error: true });
    }

    fn _confirm(&mut self, key: KeyCode) -> Action {
        match key {
            KeyCode::Enter => self
                .review
                .take()
                .map_or(Action::Continue, |finger| {
                    self._request(Task::Remove(finger))
                }),
            KeyCode::Esc => {
                self.review = None;
                Action::Continue
            }
            _ => Action::Continue,
        }
    }

    fn _enroll(&mut self) -> Action {
        let finger = self.finger();
        let candidates = self
            .queue
            .picks(Some(&finger))
            .into_iter()
            .filter(|finger| self.enrolled(*finger) == Some(false))
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return self._nothing_to_enroll(finger);
        }
        self.queue.clear();
        self._request(Task::Enroll(candidates))
    }

    fn _nothing_to_enroll(&mut self, finger: Finger) -> Action {
        let text = if self.enrolled(finger) == Some(true) {
            format!(
                "{finger} is already enrolled. Press v to verify it."
            )
        } else {
            "Select a finger without an enrolled print.".into()
        };
        self.message(Notice { text, error: true });
        Action::Continue
    }

    fn _verify(&mut self, finger: Option<Finger>) -> Action {
        let ready = self
            .reader()
            .and_then(|reader| reader.enrolled.as_ref().ok())
            .is_some_and(|enrolled| _covers(enrolled, finger));
        if ready {
            return self._request(Task::Verify(finger));
        }
        self.message(Notice {
            text: "No enrolled print for this verification.".into(),
            error: true,
        });
        Action::Continue
    }

    fn _request(&mut self, task: Task) -> Action {
        let Some(reader) = self.reader() else {
            return Action::Continue;
        };
        let request = Request::new(reader, task);
        self.message(Notice {
            text: "Waiting for fprintd…".into(),
            error: false,
        });
        Action::Work(request)
    }

    fn _switch(&mut self, device: usize) {
        self.device =
            device.min(self.readers.len().saturating_sub(1));
        self.queue.clear();
    }
}

fn _covers(enrolled: &[Finger], finger: Option<Finger>) -> bool {
    finger.map_or(!enrolled.is_empty(), |finger| {
        enrolled.contains(&finger)
    })
}
