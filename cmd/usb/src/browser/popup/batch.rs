use super::super::{
    Error, State,
    error::{
        ChooseDestinationSnafu, CollisionsSnafu,
        DestinationChangedSnafu, DuplicateSnafu, DuplicatesSnafu,
        InspectDirectorySnafu, NoPaneSnafu, NotReplaceableSnafu,
        SelectionChangedSnafu, SourceChangedSnafu,
    },
    files::{self, Choice, DeletePlan, DeleteRequest, Pick},
    pane::Pane,
    selection::Source,
    work::Job,
};
use ratatui::{crossterm::event::KeyCode, widgets::ListState};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    collections::HashSet, ffi::OsStr, os::unix::fs::MetadataExt,
    path::PathBuf,
};

pub struct Destination {
    pub cursor: ListState,
    pub moving: bool,
}

pub struct Review {
    pub entries: Vec<TransferRow>,
    pub cursor: ListState,
    pub moving: bool,
    pub target: usize,
    pub path: PathBuf,
}

pub struct TransferRow {
    pub source: usize,
    pub path: PathBuf,
    pub pick: Option<Pick>,
    initial: Choice,
}

pub struct DeleteReview {
    pub groups: Vec<DeleteGroup>,
    pub cursor: ListState,
}

pub struct DeleteGroup {
    pub path: PathBuf,
    pub plan: DeletePlan,
}

struct Pair<'a> {
    index: usize,
    source: Source<'a>,
    target: &'a Pane,
}

pub fn transfer_review(
    state: &State,
    destination: &Destination,
) -> Result<Review, Error> {
    let target_index = destination
        .cursor
        .selected()
        .context(ChooseDestinationSnafu)?;
    let target =
        state.panes.get(target_index).context(NoPaneSnafu {
            index: target_index,
        })?;
    target.check()?;
    files::writable(&target.dir)?;
    let mut entries = Vec::new();
    for (index, source) in state.sources()?.into_iter().enumerate() {
        entries.extend(_rows(
            Pair {
                index,
                source,
                target,
            },
            destination.moving,
        )?);
    }
    Ok(Review {
        entries,
        cursor: ListState::default().with_selected(Some(0)),
        moving: destination.moving,
        target: target_index,
        path: target.path(),
    })
}

pub fn start_transfer(
    state: &mut State,
    review: &Review,
) -> Result<(), Error> {
    ensure!(review.duplicates().is_empty(), DuplicatesSnafu);
    ensure!(
        !review
            .entries
            .iter()
            .filter_map(|row| row.pick.as_ref())
            .any(|pick| pick.choice == Choice::Pending),
        CollisionsSnafu
    );
    let target =
        state.panes.get(review.target).context(NoPaneSnafu {
            index: review.target,
        })?;
    target.check()?;
    ensure!(target.path() == review.path, DestinationChangedSnafu);
    files::writable(&target.dir)?;
    let mut requests = Vec::new();
    for (index, source) in state.sources()?.into_iter().enumerate() {
        let picks: Vec<Pick> = review
            .entries
            .iter()
            .filter(|row| row.source == index)
            .filter_map(|row| row.pick.clone())
            .filter(|pick| pick.choice != Choice::Skip)
            .collect();
        if picks.is_empty() {
            continue;
        }
        if review.moving {
            files::writable(source.dir)?;
        }
        requests.push(files::Request {
            source: source.dir.try_clone().context(DuplicateSnafu)?,
            target: target.dir.try_clone().context(DuplicateSnafu)?,
            picks,
            moving: review.moving,
        });
    }
    state.start(Job::Copy {
        requests,
        moving: review.moving,
    });
    Ok(())
}

pub fn delete_review(state: &State) -> Result<DeleteReview, Error> {
    let groups = state
        .sources()?
        .into_iter()
        .map(|source| {
            Ok(DeleteGroup {
                plan: files::plan_delete(source.dir, source.names)?,
                path: source.path,
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    Ok(DeleteReview {
        groups,
        cursor: ListState::default().with_selected(Some(0)),
    })
}

pub fn start_delete(
    state: &mut State,
    review: &DeleteReview,
) -> Result<(), Error> {
    let sources = state.sources()?;
    ensure!(
        sources.len() == review.groups.len(),
        SelectionChangedSnafu
    );
    let requests = sources
        .into_iter()
        .zip(&review.groups)
        .map(|(source, group)| {
            ensure!(
                source.path == group.path,
                SourceChangedSnafu { path: &group.path }
            );
            files::writable(source.dir)?;
            Ok(DeleteRequest {
                dir: source
                    .dir
                    .try_clone()
                    .context(DuplicateSnafu)?,
                plan: group.plan.clone(),
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    state.start(Job::Delete(requests));
    Ok(())
}

impl DeleteReview {
    pub fn count(&self) -> usize {
        self.groups
            .iter()
            .map(|group| group.plan.roots().len())
            .sum()
    }
}

impl Review {
    pub fn duplicates(&self) -> HashSet<&OsStr> {
        let mut seen = HashSet::new();
        self.entries
            .iter()
            .filter_map(|row| row.pick.as_ref())
            .filter(|pick| pick.choice != Choice::Skip)
            .map(|pick| pick.name.as_os_str())
            .filter(|name| !seen.insert(*name))
            .collect()
    }

    pub fn edit(&mut self, key: KeyCode) -> Result<(), Error> {
        let Some(row) =
            self.entries.get_mut(self.cursor.selected().unwrap_or(0))
        else {
            return Ok(());
        };
        let Some(pick) = &mut row.pick else {
            return Ok(());
        };
        match key {
            KeyCode::Char('s') if pick.choice == Choice::Skip => {
                pick.choice = row.initial;
            }
            KeyCode::Char('s') => pick.choice = Choice::Skip,
            KeyCode::Char('r') if row.initial == Choice::Pending => {
                ensure!(pick.replaceable, NotReplaceableSnafu);
                pick.choice = Choice::Replace;
            }
            _ => (),
        }
        Ok(())
    }
}

fn _rows(
    pair: Pair<'_>,
    moving: bool,
) -> Result<Vec<TransferRow>, Error> {
    let Pair {
        index,
        source,
        target,
    } = pair;
    // a source already in the destination is listed but never transferred
    if _same_directory(&source, target)? {
        return Ok(source
            .names
            .iter()
            .map(|name| TransferRow {
                source: index,
                path: source.path.join(name),
                pick: None,
                initial: Choice::Skip,
            })
            .collect());
    }
    if moving {
        files::writable(source.dir)?;
    }
    let picks = files::review(files::Review {
        source: source.dir,
        target: &target.dir,
        names: source.names,
    })?;
    Ok(picks
        .into_iter()
        .map(|pick| TransferRow {
            source: index,
            path: source.path.join(&pick.name),
            initial: pick.choice,
            pick: Some(pick),
        })
        .collect())
}

fn _same_directory(
    source: &Source<'_>,
    target: &Pane,
) -> Result<bool, Error> {
    let left = source
        .dir
        .metadata()
        .context(InspectDirectorySnafu { path: &source.path })?;
    let right =
        target.dir.metadata().context(InspectDirectorySnafu {
            path: target.path(),
        })?;
    Ok((left.dev(), left.ino()) == (right.dev(), right.ino()))
}
