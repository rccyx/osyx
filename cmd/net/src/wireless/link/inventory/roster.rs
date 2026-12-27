use super::error::{
    ClockSnafu, EncodeSnafu, Error, FormatSnafu, HistorySnafu,
    NoStateDirectorySnafu, SaveSnafu,
};
use crate::model::Peer;
use serde::{Deserialize, Serialize};
use snafu::{IntoError, OptionExt, ResultExt};
use std::{
    collections::BTreeMap,
    env, fs,
    io::ErrorKind,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

// a network is recognized by its gateway's hardware address, which stays
// put when the SSID is renamed and differs between two cafes that share
// a name
#[derive(Default)]
pub(super) struct Roster {
    _gateway: Option<String>,
    _path: PathBuf,
    _book: Book,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Clock {
    pub baseline: u64,
    pub now: u64,
}

#[derive(Default, Deserialize, Serialize)]
struct Book {
    baseline: u64,
    devices: BTreeMap<String, u64>,
}

// slow devices keep answering for a while after the first sweep, so
// they still belong to the baseline
pub(super) const GRACE: u64 = 5 * 60;
pub(super) const RECENT: u64 = 24 * 60 * 60;
// a busy cafe sees thousands of passing phones, the oldest go first
pub(super) const CAPACITY: usize = 4096;

impl Roster {
    pub fn mark(&mut self, peers: &mut [Peer]) -> Result<(), Error> {
        let Some(gateway) = peers.iter().find(|peer| peer.gateway)
        else {
            return Ok(());
        };
        if self._gateway.as_ref() != Some(&gateway.mac) {
            let gateway = gateway.mac.clone();
            self._open(gateway)?;
        }
        let clock = Clock {
            baseline: self._book.baseline,
            now: _now()?,
        };
        let known = self._book.devices.len();
        for peer in peers.iter_mut() {
            let first = *self
                ._book
                .devices
                .entry(peer.mac.clone())
                .or_insert(clock.now);
            peer.new = clock.fresh(first);
        }
        if self._book.devices.len() == known {
            return Ok(());
        }
        trim(&mut self._book.devices);
        self._save()
    }

    fn _open(&mut self, gateway: String) -> Result<(), Error> {
        let name: String =
            gateway.chars().filter(char::is_ascii_hexdigit).collect();
        let path = _directory()?.join(format!("{name}.json"));
        let book = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .context(FormatSnafu { path: &path })?,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                Book {
                    baseline: _now()?,
                    devices: BTreeMap::new(),
                }
            }
            Err(source) => {
                return Err(HistorySnafu { path }.into_error(source));
            }
        };
        self._gateway = Some(gateway);
        self._path = path;
        self._book = book;
        Ok(())
    }

    // written beside the target and renamed over it, so a crash never
    // leaves half a history behind
    fn _save(&self) -> Result<(), Error> {
        if let Some(directory) = self._path.parent() {
            fs::create_dir_all(directory)
                .context(SaveSnafu { path: directory })?;
        }
        let bytes =
            serde_json::to_vec(&self._book).context(EncodeSnafu)?;
        let staging = self._path.with_extension("json.tmp");
        fs::write(&staging, bytes)
            .context(SaveSnafu { path: &staging })?;
        fs::rename(&staging, &self._path)
            .context(SaveSnafu { path: &self._path })
    }
}

impl Clock {
    pub const fn fresh(self, first: u64) -> bool {
        first > self.baseline.saturating_add(GRACE)
            && self.now.saturating_sub(first) < RECENT
    }
}

pub(super) fn trim(devices: &mut BTreeMap<String, u64>) {
    let excess = devices.len().saturating_sub(CAPACITY);
    if excess == 0 {
        return;
    }
    let mut oldest: Vec<String> = devices.keys().cloned().collect();
    oldest.sort_by_key(|mac| devices.get(mac).copied());
    for mac in oldest.iter().take(excess) {
        devices.remove(mac);
    }
}

// the XDG base directory spec ignores relative paths
fn _directory() -> Result<PathBuf, Error> {
    let absolute = |path: &PathBuf| path.is_absolute();
    let state = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(absolute)
        .or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .filter(absolute)
                .map(|home| home.join(".local/state"))
        })
        .context(NoStateDirectorySnafu)?;
    Ok(state.join("net/devices"))
}

fn _now() -> Result<u64, Error> {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context(ClockSnafu)?;
    Ok(elapsed.as_secs())
}

#[cfg(test)]
#[path = "../../../../tests/unit/roster.rs"]
mod tests;
