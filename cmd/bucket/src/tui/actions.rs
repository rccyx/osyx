use super::{
    Error,
    error::{
        NoBucketSnafu, NoEntrySnafu, NothingSelectedSnafu,
        OneBucketSnafu, PrefixSlashSnafu, RelativeFolderSnafu,
        RemotePaneSnafu, TransferringSnafu,
    },
    state::{Input, Popup, Side, State},
    worker::Outcome,
};
use crate::remote::{Location, Target};
use snafu::{OptionExt, ensure};
use std::path::Path;

pub(super) struct Form {
    pub kind: Input,
    pub value: String,
}

pub(super) fn enter(state: &mut State) -> Result<(), Error> {
    let Some(entry) = state.pane().selected().cloned() else {
        return Ok(());
    };
    if !entry.directory {
        return details(state);
    }
    if state.active == Side::Local {
        return state.local(&state.root.join(&entry.key));
    }
    state.location = location(state, entry.key);
    state.load(false);
    Ok(())
}

pub(super) fn parent(state: &mut State) -> Result<(), Error> {
    if state.active == Side::Remote {
        state.location = state.location.parent();
        state.load(false);
        return Ok(());
    }
    if let Some(parent) = state.root.parent().map(Path::to_path_buf) {
        state.local(&parent)?;
    }
    Ok(())
}

pub(super) fn delete(state: &mut State) -> Result<(), Error> {
    ensure!(state.active == Side::Remote, RemotePaneSnafu);
    ensure!(state.task.is_none(), TransferringSnafu);
    let picks = state.panes.remote.picks();
    ensure!(!picks.is_empty(), NothingSelectedSnafu);
    let target = if state.location.bucket.is_empty() {
        ensure!(picks.len() == 1, OneBucketSnafu);
        let pick = picks.first().context(NothingSelectedSnafu)?;
        Target::Bucket(pick.key.clone())
    } else {
        let locations = picks
            .into_iter()
            .map(|entry| Location {
                bucket: state.location.bucket.clone(),
                key: entry.key,
            })
            .collect();
        Target::Objects(locations)
    };
    let remote = state.remote.clone();
    state.start(async move {
        Ok(Outcome::Delete(remote.plan_delete(target).await?))
    })
}

pub(super) fn details(state: &mut State) -> Result<(), Error> {
    let entry =
        state.pane().selected().context(NoEntrySnafu)?.clone();
    if state.active == Side::Local {
        state.popup = Some(Popup::Text(format!(
            "{}\n{} bytes",
            state.root.join(&entry.key).display(),
            entry.size
        )));
        return Ok(());
    }
    let remote = state.remote.clone();
    let at_buckets = state.location.bucket.is_empty();
    let location = location(state, entry.key);
    state.start(async move {
        let text = if at_buckets {
            let access = remote.access(&location.bucket).await?;
            format!("{}\n{access}", location.bucket)
        } else if entry.directory {
            location.uri()
        } else {
            remote.details(&location).await?
        };
        Ok(Outcome::Details(text))
    })
}

pub(super) fn input(state: &mut State, kind: Input) {
    let value = match kind {
        Input::Location if state.active == Side::Local => {
            state.root.to_string_lossy().into_owned()
        }
        Input::Location => state.location.uri(),
        Input::Filter => state.pane().filter.clone(),
        Input::Folder | Input::Bucket => String::new(),
    };
    state.popup = Some(Popup::Input { kind, value });
}

pub(super) fn submit(
    state: &mut State,
    form: Form,
) -> Result<(), Error> {
    let Form { kind, value } = form;
    match kind {
        Input::Filter => {
            state.pane_mut().filter = value;
            let selected =
                (state.pane().visible().count() > 0).then_some(0);
            state.pane_mut().selection.select(selected);
        }
        Input::Location if state.active == Side::Local => {
            state.local(Path::new(&value))?;
        }
        Input::Location => _relocate(state, &value)?,
        Input::Folder => _folder(state, &value)?,
        Input::Bucket => {
            let remote = state.remote.clone();
            state.start(async move {
                remote.create_bucket(&value).await?;
                Ok(Outcome::Message(format!("Created {value}")))
            })?;
        }
    }
    Ok(())
}

// at the bucket list an entry names a bucket, inside one it names a key
pub(super) fn location(state: &State, key: String) -> Location {
    if state.location.bucket.is_empty() {
        return Location {
            bucket: key,
            key: String::new(),
        };
    }
    Location {
        bucket: state.location.bucket.clone(),
        key,
    }
}

fn _relocate(state: &mut State, value: &str) -> Result<(), Error> {
    let location = if value.is_empty() || value == "s3://" {
        Location::default()
    } else {
        Location::parse(value)?
    };
    ensure!(
        location.key.is_empty() || location.key.ends_with('/'),
        PrefixSlashSnafu
    );
    state.location = location;
    state.load(false);
    Ok(())
}

fn _folder(state: &mut State, value: &str) -> Result<(), Error> {
    ensure!(!state.location.bucket.is_empty(), NoBucketSnafu);
    ensure!(
        !value.is_empty() && !value.starts_with('/'),
        RelativeFolderSnafu
    );
    let location = Location {
        bucket: state.location.bucket.clone(),
        key: format!("{}{value}", state.location.key),
    };
    let remote = state.remote.clone();
    state.start(async move {
        remote.mkdir(&location).await?;
        Ok(Outcome::Message("Folder created".into()))
    })
}
