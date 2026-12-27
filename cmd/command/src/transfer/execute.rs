use super::{
    Choice, Entry, Operation, Plan, Progress,
    error::{
        CopyDirectorySnafu, EntrySnafu, Error, FileSnafu, LinkSnafu,
        MismatchSnafu, MoveDirectorySnafu, OccupiedSnafu, ReadSnafu,
        RemoveSnafu, SameSnafu, SpecialSnafu, SymlinkSnafu,
        UnapprovedSnafu, UnplannedSnafu, UnresolvedSnafu,
    },
    plan,
};
use fs_more::{
    directory::{
        self, CollidingSubDirectoryBehaviour,
        DestinationDirectoryRule, DirectoryCopyWithProgressOptions,
        DirectoryMoveWithProgressOptions,
    },
    file::{
        self, CollidingFileBehaviour, FileCopyWithProgressOptions,
        FileMoveWithProgressOptions,
    },
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    fs::{self, Metadata},
    os::unix::fs::{MetadataExt, symlink},
    path::Path,
};

#[derive(Clone, Copy, Eq, PartialEq)]
enum Transfer {
    Copy,
    Move,
}

struct Step<'a> {
    entry: &'a Entry,
    operation: Operation,
    completed: usize,
    count: usize,
    progress: &'a mut dyn FnMut(Progress),
}

#[derive(Clone, Copy)]
struct Task<'a> {
    entry: &'a Entry,
    destination: &'a Path,
    transfer: Transfer,
}

impl Plan {
    /// Applies every approved entry in order, reporting progress as
    /// bytes move.
    ///
    /// # Errors
    ///
    /// Fails when a collision is still unresolved, or at the first
    /// entry that can't be applied, naming how many finished before.
    pub fn execute(
        &self,
        mut progress: impl FnMut(Progress),
    ) -> Result<usize, Error> {
        ensure!(self.resolved(), UnresolvedSnafu);
        let mut completed = 0_usize;
        let entries = self
            .entries
            .iter()
            .filter(|entry| entry.choice != Choice::Skip);
        for entry in entries {
            let step = Step {
                entry,
                operation: self.operation,
                completed,
                count: self.entries.len(),
                progress: &mut progress,
            };
            _apply(step).context(EntrySnafu {
                label: self.operation.label(),
                path: &entry.source,
                completed,
            })?;
            completed = completed.saturating_add(1);
        }
        Ok(completed)
    }
}

fn _apply(step: Step<'_>) -> Result<(), Error> {
    let Step {
        entry,
        operation,
        completed,
        count,
        progress,
    } = step;
    let source = &entry.source;
    let report = |finished, total| {
        progress(Progress {
            path: source.clone(),
            finished,
            total,
            completed,
            count,
        });
    };
    let transfer = match operation {
        Operation::Remove => return plan::remove(source),
        Operation::Copy => Transfer::Copy,
        Operation::Move => Transfer::Move,
    };
    let destination = entry
        .destination
        .as_deref()
        .context(UnplannedSnafu { path: source })?;
    let metadata = fs::symlink_metadata(source)
        .context(ReadSnafu { path: source })?;
    let task = Task {
        entry,
        destination,
        transfer,
    };
    _check(task, &metadata)?;
    if metadata.is_symlink() {
        return _link(task);
    }
    if metadata.is_dir() {
        return _directory(task, report);
    }
    ensure!(metadata.is_file(), SpecialSnafu { path: source });
    _file(task, report)
}

// the destination is checked again right before writing, since it
// may have changed after the plan was reviewed
fn _check(task: Task<'_>, metadata: &Metadata) -> Result<(), Error> {
    let Task {
        entry, destination, ..
    } = task;
    let source = &entry.source;
    let Ok(existing) = fs::symlink_metadata(destination) else {
        return Ok(());
    };
    ensure!(
        entry.choice == Choice::Replace,
        UnapprovedSnafu { path: destination }
    );
    ensure!(
        !existing.is_symlink(),
        SymlinkSnafu { path: destination }
    );
    ensure!(
        existing.is_dir() == metadata.is_dir(),
        MismatchSnafu { path: source }
    );
    let same = existing.dev() == metadata.dev()
        && existing.ino() == metadata.ino();
    ensure!(!same, SameSnafu { path: source });
    ensure!(!metadata.is_symlink(), OccupiedSnafu { path: source });
    Ok(())
}

fn _link(task: Task<'_>) -> Result<(), Error> {
    let Task {
        entry,
        destination,
        transfer,
    } = task;
    let source = &entry.source;
    let target =
        fs::read_link(source).context(ReadSnafu { path: source })?;
    symlink(target, destination)
        .context(LinkSnafu { path: destination })?;
    if transfer == Transfer::Move {
        fs::remove_file(source)
            .context(RemoveSnafu { path: source })?;
    }
    Ok(())
}

fn _directory(
    task: Task<'_>,
    mut report: impl FnMut(u64, u64),
) -> Result<(), Error> {
    let Task {
        entry,
        destination,
        transfer,
    } = task;
    let rule = if entry.choice == Choice::Replace {
        DestinationDirectoryRule::AllowNonEmpty {
            colliding_file_behaviour:
                CollidingFileBehaviour::Overwrite,
            colliding_subdirectory_behaviour:
                CollidingSubDirectoryBehaviour::Continue,
        }
    } else {
        DestinationDirectoryRule::DisallowExisting
    };
    match transfer {
        Transfer::Copy => directory::copy_directory_with_progress(
            &entry.source,
            destination,
            DirectoryCopyWithProgressOptions {
                destination_directory_rule: rule,
                ..Default::default()
            },
            |state| report(state.bytes_finished, state.bytes_total),
        )
        .map(drop)
        .context(CopyDirectorySnafu),
        Transfer::Move => directory::move_directory_with_progress(
            &entry.source,
            destination,
            DirectoryMoveWithProgressOptions {
                destination_directory_rule: rule,
                ..Default::default()
            },
            |state| report(state.bytes_finished, state.bytes_total),
        )
        .map(drop)
        .context(MoveDirectorySnafu),
    }
}

fn _file(
    task: Task<'_>,
    mut report: impl FnMut(u64, u64),
) -> Result<(), Error> {
    let Task {
        entry,
        destination,
        transfer,
    } = task;
    let rule = if entry.choice == Choice::Replace {
        CollidingFileBehaviour::Overwrite
    } else {
        CollidingFileBehaviour::Abort
    };
    let transferred = match transfer {
        Transfer::Copy => file::copy_file_with_progress(
            &entry.source,
            destination,
            FileCopyWithProgressOptions {
                colliding_file_behaviour: rule,
                ..Default::default()
            },
            |state| report(state.bytes_finished, state.bytes_total),
        )
        .map(drop),
        Transfer::Move => file::move_file_with_progress(
            &entry.source,
            destination,
            FileMoveWithProgressOptions {
                colliding_file_behaviour: rule,
                ..Default::default()
            },
            |state| report(state.bytes_finished, state.bytes_total),
        )
        .map(drop),
    };
    transferred.context(FileSnafu)
}
