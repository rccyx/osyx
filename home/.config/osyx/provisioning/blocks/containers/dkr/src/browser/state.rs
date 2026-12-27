use super::{
    Modal, Work,
    error::{Error, NoSelectionSnafu},
};
use crate::engine::{Health, Inventory, Key, Kind, Resource, Update};
use ratatui::widgets::ListState;
use snafu::OptionExt;
use std::{cmp::Ordering, collections::BTreeSet, sync::Arc};
use tokio::sync::watch::Receiver;
use tui::Movement;

#[derive(Default)]
pub(super) struct Browser {
    pub kind: Kind,
    pub query: String,
    pub inventory: Option<Arc<Inventory>>,
    pub health: Health,
    pub rows: Vec<Resource>,
    pub marks: BTreeSet<Key>,
    pub cursor: ListState,
    pub modal: Option<Modal>,
    pub work: Option<Work>,
    pub notice: String,
    pub page: usize,
    pub size_sort: bool,
}

impl Browser {
    pub fn absorb(
        &mut self,
        updates: &mut Receiver<Option<Update>>,
    ) -> bool {
        let Ok(changed) = updates.has_changed() else {
            // the sender lives in the watch task, so it only goes
            // away when that task dies
            return self._stopped();
        };
        if !changed {
            return false;
        }
        // cloning the Arcs out releases the watch lock before rebuilding
        let update = updates.borrow_and_update().clone();
        if let Some(update) = update {
            self._update(&update);
        }
        true
    }

    pub fn rebuild(&mut self) {
        let selected = self.current().map(Resource::key);
        let query = self.query.to_lowercase();
        if let Some(inventory) = &self.inventory {
            self.marks
                .retain(|key| inventory.resources.contains_key(key));
        }
        self.rows = self
            .inventory
            .iter()
            .flat_map(|inventory| inventory.resources.values())
            .filter(|row| {
                row.kind == self.kind && _matches(row, &query)
            })
            .cloned()
            .collect();
        self._sort();
        let index = self
            .rows
            .iter()
            .position(|row| selected.as_ref() == Some(&row.key()))
            .or_else(|| (!self.rows.is_empty()).then_some(0));
        self.cursor.select(index);
    }

    pub fn current(&self) -> Option<&Resource> {
        self.cursor
            .selected()
            .and_then(|index| self.rows.get(index))
    }

    pub fn choose(&self) -> Result<&Resource, Error> {
        self.current().context(NoSelectionSnafu)
    }

    pub fn targets(&self) -> Result<Vec<Resource>, Error> {
        let marked: Vec<_> = self
            .inventory
            .iter()
            .flat_map(|inventory| {
                self.marks
                    .iter()
                    .filter_map(|key| inventory.resources.get(key))
            })
            .filter(|row| row.kind == self.kind)
            .cloned()
            .collect();
        if marked.is_empty() {
            return Ok(vec![self.choose()?.clone()]);
        }
        Ok(marked)
    }

    pub fn move_cursor(&mut self, next: bool) {
        if self.cursor.selected().is_some() {
            tui::navigate(
                &mut self.cursor,
                Movement {
                    count: self.rows.len(),
                    forward: next,
                    wrap: false,
                },
            );
        }
    }

    pub fn toggle_mark(&mut self) {
        if let Some(key) = self.current().map(Resource::key)
            && !self.marks.remove(&key)
        {
            self.marks.insert(key);
        }
    }

    fn _update(&mut self, update: &Update) {
        if let Some(inventory) = &update.inventory
            && self
                .inventory
                .as_ref()
                .is_none_or(|old| !Arc::ptr_eq(old, inventory))
        {
            self.inventory = Some(Arc::clone(inventory));
            self.rebuild();
        }
        self.health.clone_from(&update.health);
    }

    fn _stopped(&mut self) -> bool {
        if matches!(self.health, Health::Stopped) {
            return false;
        }
        self.health = Health::Stopped;
        true
    }

    fn _sort(&mut self) {
        if self.kind == Kind::Image && self.size_sort {
            self.rows.sort_by(_largest_first);
        } else {
            self.rows
                .sort_by(|left, right| left.name.cmp(&right.name));
        }
    }
}

fn _largest_first(left: &Resource, right: &Resource) -> Ordering {
    right
        .size
        .cmp(&left.size)
        .then_with(|| left.name.cmp(&right.name))
}

fn _matches(row: &Resource, query: &str) -> bool {
    let fields = format!("{} {} {}", row.name, row.details, row.id)
        .to_lowercase();
    query.split_whitespace().all(|term| fields.contains(term))
}
