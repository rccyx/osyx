use super::{
    super::{Error, Inventory, Kind, Resource, State},
    error::{NotRemovableSnafu, NothingSelectedSnafu},
};
use snafu::ensure;
use time::{Duration, OffsetDateTime};

pub enum Scope {
    Selected,
    Clean,
    Wipe(Option<Kind>),
}

pub struct Plan {
    pub scope: Scope,
    pub targets: Vec<Resource>,
    pub unknown_age: usize,
}

const CLEAN_AGE: Duration = Duration::hours(24);

pub(super) fn cutoff() -> i64 {
    OffsetDateTime::now_utc()
        .saturating_sub(CLEAN_AGE)
        .unix_timestamp()
}

impl Plan {
    pub fn selected(targets: Vec<Resource>) -> Result<Self, Error> {
        ensure!(!targets.is_empty(), NothingSelectedSnafu);
        ensure!(targets.iter().all(_unused), NotRemovableSnafu);
        Ok(Self {
            scope: Scope::Selected,
            targets,
            unknown_age: 0,
        })
    }

    pub fn from_inventory(
        inventory: &Inventory,
        scope: Scope,
    ) -> Self {
        let rows = inventory.resources.values();
        match scope {
            Scope::Clean => _clean(rows),
            Scope::Wipe(kind) => _wipe(rows, kind),
            Scope::Selected => Self {
                scope,
                targets: Vec::new(),
                unknown_age: 0,
            },
        }
    }

    pub const fn title(&self) -> &'static str {
        match self.scope {
            Scope::Selected => "Remove",
            Scope::Clean => "Clean · created more than 24 hours ago",
            Scope::Wipe(Some(Kind::Container)) => "Wipe containers",
            Scope::Wipe(Some(Kind::Image)) => "Wipe images",
            Scope::Wipe(Some(Kind::Volume)) => "Wipe volumes",
            Scope::Wipe(_) => "Wipe containers, images and volumes",
        }
    }

    pub const fn wipe(&self) -> bool {
        matches!(self.scope, Scope::Wipe(_))
    }
}

fn _clean<'a>(rows: impl Iterator<Item = &'a Resource>) -> Plan {
    let cutoff = cutoff();
    let mut targets = Vec::new();
    let mut unknown_age = 0_usize;
    for row in rows.filter(|row| _unused(row)) {
        match row.created {
            Some(created) if created < cutoff => {
                targets.push(row.clone());
            }
            Some(_) => (),
            None => unknown_age = unknown_age.saturating_add(1),
        }
    }
    Plan {
        scope: Scope::Clean,
        targets,
        unknown_age,
    }
}

// networks are read-only here, so no wipe ever reaches them
fn _wipe<'a>(
    rows: impl Iterator<Item = &'a Resource>,
    kind: Option<Kind>,
) -> Plan {
    let targets = rows
        .filter(|row| row.kind != Kind::Network)
        .filter(|row| kind.is_none_or(|kind| kind == row.kind))
        .cloned()
        .collect();
    Plan {
        scope: Scope::Wipe(kind),
        targets,
        unknown_age: 0,
    }
}

fn _unused(row: &Resource) -> bool {
    match row.kind {
        Kind::Container => row.state == State::Stopped,
        Kind::Image | Kind::Volume => row.used_by.is_empty(),
        Kind::Network => false,
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/plan.rs"]
mod tests;
