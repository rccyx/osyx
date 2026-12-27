use crate::{
    journal::{self, Entry, Query},
    model::{Action, Detail, Kind, Sample, Scope, Unit},
};
use ratatui::widgets::ListState;
use std::{error::Error, time::Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    System,
    User,
    Journal,
}

pub enum Effect {
    None,
    Quit,
    Refresh,
    Operate(Operation),
}

pub struct Operation {
    pub name: String,
    pub action: Action,
}

#[derive(Clone)]
pub enum Popup {
    Actions {
        name: String,
        actions: Vec<Action>,
        selected: usize,
    },
    Review {
        name: String,
        action: Action,
    },
    Search,
    Entry(Entry),
    Export(String),
    Filter {
        query: Query,
        scope: Scope,
    },
}

pub struct Changes {
    pub scope: bool,
    pub detail: bool,
    pub journal: bool,
}

pub struct State {
    pub scope: Scope,
    pub tab: Tab,
    pub kind: Kind,
    pub units: Vec<Unit>,
    pub list: ListState,
    pub detail: Detail,
    pub part: usize,
    pub offset: u16,
    pub message: String,
    pub popup: Option<Popup>,
    pub search: String,
    pub filter: usize,
    pub sort: usize,
    pub changes: Changes,
    pub busy: bool,
    pub connected: bool,
    pub query: Query,
    pub entries: Vec<Entry>,
    pub log_list: ListState,
    pub paused: bool,
    _sample: Instant,
}

const READING: &str = "Reading systemd…";

impl State {
    pub fn new(scope: Scope) -> Self {
        Self {
            scope,
            tab: if scope == Scope::User {
                Tab::User
            } else {
                Tab::System
            },
            kind: Kind::Service,
            units: Vec::new(),
            list: ListState::default(),
            detail: Detail::default(),
            part: 0,
            offset: 0,
            message: READING.into(),
            popup: None,
            search: String::new(),
            filter: 0,
            sort: 0,
            changes: Changes {
                scope: false,
                detail: true,
                journal: false,
            },
            busy: false,
            connected: false,
            query: Query {
                follow: true,
                boot: Some("0".into()),
                lines: 200,
                ..Query::default()
            },
            entries: Vec::new(),
            log_list: ListState::default(),
            paused: false,
            _sample: Instant::now(),
        }
    }

    pub fn in_journal(&self) -> bool {
        self.tab == Tab::Journal
    }

    pub fn visible(&self) -> Vec<&Unit> {
        let mut units: Vec<_> = self
            .units
            .iter()
            .filter(|unit| {
                unit.name.ends_with(self.kind.suffix())
                    && (self.search.is_empty()
                        || unit
                            .name
                            .to_lowercase()
                            .contains(&self.search.to_lowercase())
                        || unit
                            .description
                            .to_lowercase()
                            .contains(&self.search.to_lowercase()))
                    && match self.filter {
                        1 => unit.active == "active",
                        2 => matches!(
                            unit.active.as_str(),
                            "inactive" | "unloaded"
                        ),
                        3 => unit.active == "failed",
                        4 => unit.startup == "enabled",
                        5 => unit.startup == "disabled",
                        6 => unit.startup.starts_with("masked"),
                        _ => true,
                    }
            })
            .collect();
        match self.sort {
            1 => units.sort_by_key(|unit| {
                std::cmp::Reverse(unit.stats.cpu_rate)
            }),
            2 => units.sort_by_key(|unit| {
                std::cmp::Reverse(unit.stats.memory)
            }),
            _ => (),
        }
        units
    }

    pub fn selected(&self) -> Option<&Unit> {
        self.visible()
            .get(self.list.selected().unwrap_or(0))
            .copied()
    }

    pub fn update(&mut self, mut units: Vec<Unit>) {
        let selected = self.selected().map(|unit| unit.name.clone());
        let elapsed = self._sample.elapsed();
        let pairs = units.iter_mut().filter_map(|unit| {
            let old = self
                .units
                .iter()
                .find(|old| old.name == unit.name)?;
            Some((unit, old))
        });
        for (unit, old) in pairs {
            unit.stats.sample(Sample {
                previous: &old.stats,
                elapsed,
            });
        }
        self._sample = Instant::now();
        self.units = units;
        self.connected = true;
        let position = self
            .visible()
            .iter()
            .position(|unit| Some(&unit.name) == selected.as_ref());
        self.list.select(position.or(Some(0)));
        self.changes.detail = true;
        if self.message == READING {
            self.message = "Connected to systemd".into();
        }
    }

    pub fn change_tab(&mut self, forward: bool) {
        self.tab = match (self.tab, forward) {
            (Tab::System, true) | (Tab::Journal, false) => Tab::User,
            (Tab::User, true) | (Tab::System, false) => Tab::Journal,
            (Tab::Journal, true) | (Tab::User, false) => Tab::System,
        };
        self.changes.journal = true;
        let scope = match self.tab {
            Tab::Journal => {
                self.query.unit = None;
                self.search.clear();
                return;
            }
            Tab::System => Scope::System,
            Tab::User => Scope::User,
        };
        if scope != self.scope {
            self._switch(scope);
        }
    }

    pub fn logs(&mut self) {
        let name = self.selected().map(|unit| unit.name.clone());
        self.tab = Tab::Journal;
        self.query.unit = name;
        self.query.follow = true;
        self.paused = false;
        self.search.clear();
        self.changes.journal = true;
    }

    pub fn visible_logs(&self) -> Vec<&Entry> {
        self.entries
            .iter()
            .filter(|entry| {
                self.search.is_empty()
                    || entry
                        .line()
                        .to_lowercase()
                        .contains(&self.search.to_lowercase())
            })
            .collect()
    }

    pub fn push(&mut self, entry: Entry) {
        self.entries.push(entry);
        if self.entries.len() > 1000 {
            self.entries.remove(0);
        }
        if !self.paused {
            self.log_list
                .select(self.visible_logs().len().checked_sub(1));
        }
    }

    pub fn select(&mut self, forward: bool) {
        if self.in_journal() {
            self.paused = true;
            let count = self.visible_logs().len();
            tui::navigate(
                &mut self.log_list,
                tui::Movement {
                    count,
                    forward,
                    wrap: false,
                },
            );
        } else {
            let count = self.visible().len();
            tui::navigate(
                &mut self.list,
                tui::Movement {
                    count,
                    forward,
                    wrap: true,
                },
            );
            self.detail = Detail::default();
            self.changes.detail = true;
            self.offset = 0;
        }
    }

    pub fn reset_cursor(&mut self) {
        self.list.select(Some(0));
        self.log_list.select(Some(0));
        self.detail = Detail::default();
        self.changes.detail = true;
    }

    pub fn action(&mut self, action: Action) -> Effect {
        if self.busy {
            return Effect::None;
        }
        let Some(unit) = self.selected() else {
            return Effect::None;
        };
        let name = unit.name.clone();
        if !unit.actions().contains(&action) {
            self.message =
                format!("{} unavailable for {name}", action.label());
            return Effect::None;
        }
        if action.review() {
            self.popup = Some(Popup::Review { name, action });
            return Effect::None;
        }
        Effect::Operate(Operation { name, action })
    }

    pub fn showing(&self, name: &str) -> bool {
        self.selected().is_some_and(|unit| unit.name == name)
    }

    pub fn fail(&mut self, error: &dyn Error) {
        self.message = tui::error_chain(error);
    }

    pub fn disconnect(&mut self, error: &dyn Error) {
        self.connected = false;
        self.fail(error);
    }

    pub fn end(&mut self, outcome: Result<(), journal::Error>) {
        if let Err(error) = outcome {
            self.fail(&error);
        }
    }

    fn _switch(&mut self, scope: Scope) {
        self.scope = scope;
        self.connected = false;
        self.changes.scope = true;
        self.units.clear();
        self.detail = Detail::default();
        self.list.select(Some(0));
        self.message = READING.into();
    }
}
