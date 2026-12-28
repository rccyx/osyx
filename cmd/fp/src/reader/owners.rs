use super::{_enrolled, scan::Session};
use crate::finger::Finger;
use std::fs;

#[cfg(test)]
#[path = "../../tests/unit/owners.rs"]
mod tests;

pub(super) struct Owner {
    pub name: String,
    pub fingers: Vec<Finger>,
}

// fprintd keeps one folder per account here and has no call to list them
const PRINTS: &str = "/var/lib/fprint";

pub(super) async fn saved(session: &Session<'_, '_>) -> String {
    let mut names = vec![session.user.to_owned()];
    names.extend(
        fs::read_dir(PRINTS)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| name != session.user),
    );
    let mut owners = Vec::new();
    for name in names {
        let fingers = _enrolled(session.device, &name)
            .await
            .unwrap_or_default();
        if !fingers.is_empty() {
            owners.push(Owner { name, fingers });
        }
    }
    _describe(session.user, &owners)
}

fn _describe(user: &str, owners: &[Owner]) -> String {
    if owners.is_empty() {
        return "No account lists it, so it's a leftover \
                inside the reader"
            .into();
    }
    let saved = owners
        .iter()
        .map(|owner| {
            let fingers = owner
                .fingers
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            format!("{fingers} ({})", owner.name)
        })
        .collect::<Vec<_>>()
        .join(", ");
    let other = owners.iter().find(|owner| owner.name != user);
    other.map_or_else(
        || format!("Saved now: {saved}"),
        |other| {
            format!(
                "Saved now: {saved}. To clear another account: \
                 sudo fprintd-delete {}",
                other.name
            )
        },
    )
}
