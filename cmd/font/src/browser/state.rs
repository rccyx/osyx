use super::{
    Error,
    families::{Families, FamilyRows},
    files::Files,
    jobs::{Catalog, Job, Report, Review},
    preview::{Preview, Request},
};
use crate::{catalog::Face, settings::Target};
use ratatui::{
    crossterm::event::{KeyCode, KeyEvent},
    widgets::ListState,
};

pub(super) enum Action {
    Continue,
    Work(Box<Job>),
    Quit,
}

#[derive(Default)]
pub(super) enum Mode {
    #[default]
    Browse,
    Filter,
    Sample,
    Files(Files),
    Targets,
    Defaults(Vec<String>),
    Review(Review),
}

pub(super) struct State {
    pub mode: Mode,
    pub families: Families,
    pub query: String,
    pub sample: String,
    pub points: u16,
    pub targets: ListState,
    pub preview: Preview,
    pub notice: String,
    pub error: bool,
    pub scroll: u16,
}

#[derive(Clone, Copy)]
pub struct ListKey {
    pub key: KeyCode,
    pub count: usize,
}

const SAMPLE: &str = "The quick brown fox jumps over the lazy dog.";

pub(super) fn navigate(cursor: &mut ListState, list_key: ListKey) {
    let ListKey { key, count } = list_key;
    let forward = match key {
        KeyCode::Down | KeyCode::Char('j') => true,
        KeyCode::Up | KeyCode::Char('k') => false,
        _ => return,
    };
    tui::navigate(
        cursor,
        tui::Movement {
            count,
            forward,
            wrap: false,
        },
    );
}

impl Action {
    pub(super) fn work(job: Job) -> Self {
        Self::Work(Box::new(job))
    }
}

impl Default for State {
    fn default() -> Self {
        Self {
            mode: Mode::Browse,
            families: Families::default(),
            query: String::new(),
            sample: SAMPLE.into(),
            points: 11,
            targets: ListState::default().with_selected(Some(0)),
            preview: Preview::default(),
            notice: String::new(),
            error: false,
            scroll: 0,
        }
    }
}

impl State {
    pub(super) fn selected(&self) -> Option<&Face> {
        self.families.selected(&self.query)
    }

    pub(super) fn preview_request(&mut self) -> Option<Request> {
        let request = self._request();
        self.preview.select(request)
    }

    pub(super) fn receive(&mut self, report: Result<Report, Error>) {
        self.error = report.is_err();
        self.notice.clear();
        self.scroll = 0;
        match report {
            Ok(Report::Catalog(catalog)) => self._catalog(catalog),
            Ok(Report::Defaults(lines)) => {
                self.mode = Mode::Defaults(lines);
            }
            Ok(Report::Files(files)) => {
                self.mode = Mode::Files(files);
            }
            Ok(Report::Review(review)) => {
                self.mode = Mode::Review(review);
            }
            Ok(Report::Applied(message)) => {
                self.mode = Mode::Browse;
                self.notice = message;
            }
            Err(error) => self.notice = tui::error_chain(&error),
        }
    }

    pub(super) fn key(&mut self, event: KeyEvent) -> Action {
        if tui::is_interrupt(event) {
            return Action::Quit;
        }
        let key = event.code;
        match &mut self.mode {
            Mode::Browse => self._browse(key),
            Mode::Filter | Mode::Sample => self._edit(key),
            Mode::Files(_) => self._files(key),
            Mode::Targets => self._target(key),
            Mode::Defaults(_) | Mode::Review(_) => self._review(key),
        }
    }

    pub(super) fn paste(&mut self, text: &str) {
        match self.mode {
            Mode::Filter => {
                _append(&mut self.query, text);
                self.families.filter(&self.query);
            }
            Mode::Sample => _append(&mut self.sample, text),
            _ => {}
        }
    }

    // an import lands on its first new face, a refresh keeps the selection
    fn _catalog(&mut self, catalog: Catalog) {
        let Catalog {
            faces,
            installed,
            refreshed,
        } = catalog;
        if !installed.is_empty() {
            self.query.clear();
            self.notice =
                format!("Imported {} files", installed.len());
        }
        if refreshed {
            self.notice = "Refreshed installed fonts".into();
        }
        self.mode = Mode::Browse;
        self.families.replace(FamilyRows {
            faces,
            installed: &installed,
            query: &self.query,
        });
        self.preview.invalidate();
    }

    fn _files(&mut self, key: KeyCode) -> Action {
        let Mode::Files(files) = &mut self.mode else {
            return Action::Continue;
        };
        let (mode, action) = files.key(key);
        if let Some(mode) = mode {
            self.mode = mode;
        }
        action
    }

    fn _request(&self) -> Option<Request> {
        if !matches!(
            self.mode,
            Mode::Browse
                | Mode::Filter
                | Mode::Sample
                | Mode::Targets
        ) {
            return None;
        }
        Some(Request {
            face: self.selected()?.clone(),
            sample: self.sample.clone(),
            points: self.points,
        })
    }

    fn _browse(&mut self, key: KeyCode) -> Action {
        match key {
            KeyCode::Char('q') => return Action::Quit,
            KeyCode::Esc if self.families.title().is_none() => {
                return Action::Quit;
            }
            KeyCode::Esc | KeyCode::Left
                if self.families.title().is_some() =>
            {
                self.families.back(&self.query);
            }
            KeyCode::Char('/') => self.mode = Mode::Filter,
            KeyCode::Char('s') => self.mode = Mode::Sample,
            KeyCode::Char('d') => return Action::work(Job::Defaults),
            KeyCode::Char('i') => return Action::work(Job::Files),
            KeyCode::Char('r') => return Action::work(Job::Refresh),
            KeyCode::Enter | KeyCode::Right
                if self.families.title().is_none() =>
            {
                self.families.enter(&self.query);
            }
            KeyCode::Enter if self.selected().is_some() => {
                self.mode = Mode::Targets;
            }
            _ => {
                let count = self.families.len();
                navigate(
                    &mut self.families.cursor,
                    ListKey { key, count },
                );
            }
        }
        Action::Continue
    }

    fn _edit(&mut self, key: KeyCode) -> Action {
        let (input, filter) = if matches!(self.mode, Mode::Filter) {
            (&mut self.query, true)
        } else {
            (&mut self.sample, false)
        };
        match key {
            KeyCode::Enter | KeyCode::Esc => self.mode = Mode::Browse,
            KeyCode::Backspace => {
                input.pop();
            }
            KeyCode::Char(ch)
                if !ch.is_control()
                    && input.chars().count() < 160 =>
            {
                input.push(ch);
            }
            _ => {}
        }
        if filter && matches!(self.mode, Mode::Filter) {
            self.families.filter(&self.query);
        }
        Action::Continue
    }

    fn _target(&mut self, key: KeyCode) -> Action {
        match key {
            KeyCode::Esc => self.mode = Mode::Browse,
            KeyCode::Char('+') => {
                self.points = self.points.saturating_add(1).min(48);
            }
            KeyCode::Char('-') => {
                self.points = self.points.saturating_sub(1).max(6);
            }
            KeyCode::Enter => return self._prepare(),
            _ => {
                navigate(
                    &mut self.targets,
                    ListKey {
                        key,
                        count: Target::ALL.len(),
                    },
                );
            }
        }
        Action::Continue
    }

    fn _review(&mut self, key: KeyCode) -> Action {
        match key {
            KeyCode::Esc => {
                self.mode = Mode::Browse;
                self.scroll = 0;
            }
            KeyCode::Enter => return self._apply(),
            KeyCode::Down | KeyCode::Char('j') => {
                self.scroll = self.scroll.saturating_add(1);
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.scroll = self.scroll.saturating_sub(1);
            }
            _ => {}
        }
        Action::Continue
    }

    fn _prepare(&self) -> Action {
        let target = self
            .targets
            .selected()
            .and_then(|index| Target::ALL.get(index));
        match (self.selected(), target) {
            (Some(face), Some(target)) => Action::work(Job::Prepare(
                face.clone(),
                *target,
                self.points,
            )),
            _ => Action::Continue,
        }
    }

    // only a review can be applied, the defaults page just scrolls
    fn _apply(&mut self) -> Action {
        match std::mem::take(&mut self.mode) {
            Mode::Review(plan) => Action::work(Job::Apply(plan)),
            mode => {
                self.mode = mode;
                Action::Continue
            }
        }
    }
}

fn _append(input: &mut String, text: &str) {
    let remaining = 160_usize.saturating_sub(input.chars().count());
    input.extend(
        text.chars().filter(|ch| !ch.is_control()).take(remaining),
    );
}
