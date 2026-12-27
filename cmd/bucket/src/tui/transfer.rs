use super::{
    Error, actions,
    error::{DestinationSnafu, QueuedSnafu, WholeBucketSnafu},
    state::State,
    worker::Outcome,
};
use crate::{
    remote::Location,
    transfer::{Plan, Request},
};
use snafu::ensure;

pub(super) fn upload(state: &mut State) -> Result<(), Error> {
    ensure!(!state.location.bucket.is_empty(), DestinationSnafu);
    let sources = state
        .panes
        .local
        .picks()
        .iter()
        .map(|entry| state.root.join(&entry.key))
        .collect();
    let request = Request::Upload {
        sources,
        destination: state.location.clone(),
    };
    _review(state, request)
}

pub(super) fn download(state: &mut State) -> Result<(), Error> {
    let request = Request::Download {
        sources: downloads(state),
        destination: state.root.clone(),
    };
    _review(state, request)
}

pub(super) fn bucket(state: &mut State) -> Result<(), Error> {
    ensure!(!state.location.bucket.is_empty(), WholeBucketSnafu);
    let request = Request::Download {
        sources: vec![Location {
            bucket: state.location.bucket.clone(),
            key: String::new(),
        }],
        destination: state.root.clone(),
    };
    _review(state, request)
}

pub(super) fn downloads(state: &State) -> Vec<Location> {
    state
        .panes
        .remote
        .picks()
        .into_iter()
        .map(|entry| actions::location(state, entry.key))
        .collect()
}

fn _review(state: &mut State, request: Request) -> Result<(), Error> {
    ensure!(state.task.is_none(), QueuedSnafu);
    let remote = state.remote.clone();
    state.start(async move {
        Ok(Outcome::Review(Plan::prepare(&remote, request).await?))
    })
}
