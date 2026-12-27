use super::state::describe;
use crate::{
    app::{self, Outcome, Profile},
    profile::Name,
    tunnel::Status,
};
use std::thread::{self, JoinHandle};

pub(super) enum Job {
    Connect(Profile),
    Disconnect,
    Remove(Name),
    Refresh,
}

pub(super) struct Completion {
    pub operation: Result<Option<Outcome>, String>,
    pub status: Result<Status, String>,
    pub profiles: Result<Option<Vec<Name>>, String>,
}

pub(super) fn start(job: Job) -> JoinHandle<Completion> {
    thread::spawn(move || {
        let operation = match job {
            Job::Connect(profile) => app::connect(profile).map(Some),
            Job::Disconnect => app::disconnect().map(Some),
            Job::Remove(name) => app::remove(name).map(Some),
            Job::Refresh => Ok(None),
        };
        Completion {
            operation: operation.map_err(|error| describe(&error)),
            status: app::status().map_err(|error| describe(&error)),
            profiles: app::profiles()
                .map_err(|error| describe(&error)),
        }
    })
}

impl Job {
    pub fn label(&self) -> String {
        match self {
            Self::Connect(profile) => {
                format!("Connecting {}", profile.name())
            }
            Self::Disconnect => "Disconnecting".into(),
            Self::Remove(name) => format!("Removing {name}"),
            Self::Refresh => "Refreshing status".into(),
        }
    }
}
