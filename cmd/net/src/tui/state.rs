use super::popup::Popup;
use crate::model::{
    Advertisement, Device, Known, Link, Network, Peer, Security,
    Snapshot,
};
use ratatui::widgets::ListState;
use std::{collections::VecDeque, time::Instant};
use tui::{Movement, navigate};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Tab {
    Networks,
    Saved,
    Devices,
}

pub(super) struct State {
    pub snapshot: Snapshot,
    pub stale: Option<String>,
    pub device_path: Option<String>,
    pub tab: Tab,
    pub networks: ListState,
    pub saved: ListState,
    pub devices: ListState,
    pub popup: Option<Popup>,
    pub busy: Option<&'static str>,
    pub cancelable: bool,
    pub activity: VecDeque<Entry>,
    pub observed: Option<Instant>,
    _preferred: Option<String>,
    _started: Instant,
}

pub(super) enum Observed<'a> {
    Peer(&'a Peer),
    Advertised(&'a Advertisement),
}

impl Observed<'_> {
    fn _identity(&self) -> &str {
        match self {
            Self::Peer(peer) => &peer.mac,
            Self::Advertised(device) => &device.hostname,
        }
    }
}

pub(super) struct Entry {
    pub seconds: u64,
    pub text: String,
    pub error: bool,
}

impl State {
    pub fn new(preferred: Option<String>, tab: Tab) -> Self {
        Self {
            snapshot: Snapshot::default(),
            stale: None,
            device_path: None,
            tab,
            networks: ListState::default(),
            saved: ListState::default(),
            devices: ListState::default(),
            popup: None,
            busy: None,
            cancelable: false,
            activity: VecDeque::new(),
            observed: None,
            _preferred: preferred,
            _started: Instant::now(),
        }
    }

    pub fn device(&self) -> Option<&Device> {
        self.snapshot.devices.iter().find(|device| {
            Some(&device.path) == self.device_path.as_ref()
        })
    }

    pub fn selected_interface(&self) -> Option<&str> {
        self.device()
            .map(|device| device.name.as_str())
            .or(self._preferred.as_deref())
    }

    pub fn visible(&self) -> impl Iterator<Item = &Network> {
        self.snapshot.networks.iter().filter(|network| {
            Some(&network.device) == self.device_path.as_ref()
        })
    }

    pub fn network(&self) -> Option<&Network> {
        self.visible().nth(self.networks.selected()?)
    }

    pub fn known(&self) -> Option<&Known> {
        self.snapshot.known.get(self.saved.selected()?)
    }

    pub fn discovered(&self) -> impl Iterator<Item = Observed<'_>> {
        self.connected_link().into_iter().flat_map(|link| {
            link.peers.iter().flatten().map(Observed::Peer).chain(
                link.advertised.iter().map(Observed::Advertised),
            )
        })
    }

    pub fn selected_peer(&self) -> Option<Observed<'_>> {
        self.discovered().nth(self.devices.selected()?)
    }

    pub fn discovery_ready(&self) -> bool {
        self.connected_link()
            .is_some_and(|link| link.peers.is_some())
    }

    pub fn connected_link(&self) -> Option<&Link> {
        if self.stale.is_some() {
            return None;
        }
        let device = self.device()?;
        self.snapshot.connected(device)?;
        self.snapshot.link(device)
    }

    pub fn replace(&mut self, snapshot: Snapshot) {
        let old_network = self.network().map(|network| {
            (network.name.clone(), network.security.clone())
        });
        let old_peer = self
            .selected_peer()
            .map(|peer| peer._identity().to_owned());
        let old_known = self.known().map(|known| known.path.clone());
        self.snapshot = snapshot;
        self.stale = None;
        self.device_path = self._select_device();
        let network_index = self
            .visible()
            .position(|network| _same(network, old_network.as_ref()));
        let count = self.visible().count();
        let known_index =
            self.snapshot.known.iter().position(|known| {
                Some(&known.path) == old_known.as_ref()
            });
        self.networks.select(_selection(Selection {
            position: network_index,
            count,
            previous: self.networks.selected(),
        }));
        self.saved.select(_selection(Selection {
            position: known_index,
            count: self.snapshot.known.len(),
            previous: self.saved.selected(),
        }));
        self._select_peer(old_peer.as_deref());
        self.observed = Some(Instant::now());
    }

    pub fn next_device(&mut self) {
        let count = self.snapshot.devices.len();
        let current =
            self.snapshot.devices.iter().position(|device| {
                Some(&device.path) == self.device_path.as_ref()
            });
        let next = Movement {
            count,
            forward: true,
            wrap: true,
        }
        .index(current.unwrap_or_else(|| count.saturating_sub(1)));
        let Some(next) =
            next.and_then(|index| self.snapshot.devices.get(index))
        else {
            return;
        };
        self.device_path = Some(next.path.clone());
        self._preferred = Some(next.name.clone());
        self.networks
            .select((self.visible().count() > 0).then_some(0));
        self._select_peer(None);
    }

    pub const fn move_tab(&mut self, forward: bool) {
        self.tab = match (self.tab, forward) {
            (Tab::Networks, true) | (Tab::Devices, false) => {
                Tab::Saved
            }
            (Tab::Saved, true) | (Tab::Networks, false) => {
                Tab::Devices
            }
            (Tab::Devices, true) | (Tab::Saved, false) => {
                Tab::Networks
            }
        };
    }

    pub fn navigate(&mut self, forward: bool) {
        let (cursor, count) = match self.tab {
            Tab::Networks => {
                let count = self.visible().count();
                (&mut self.networks, count)
            }
            Tab::Saved => {
                (&mut self.saved, self.snapshot.known.len())
            }
            Tab::Devices => {
                let count = self.discovered().count();
                (&mut self.devices, count)
            }
        };
        navigate(
            cursor,
            Movement {
                count,
                forward,
                wrap: true,
            },
        );
    }

    pub fn log(&mut self, message: &str) {
        self._record(Activity::Info(message));
    }

    pub fn fail(&mut self, message: &str) {
        self._record(Activity::Error(message));
    }

    fn _record(&mut self, activity: Activity<'_>) {
        let (message, error) = match activity {
            Activity::Info(message) => (message, false),
            Activity::Error(message) => (message, true),
        };
        let text = tui::escape_control(message);
        if self.activity.front().is_some_and(|entry| {
            entry.text == text && entry.error == error
        }) {
            return;
        }
        self.activity.push_front(Entry {
            seconds: self._started.elapsed().as_secs(),
            text,
            error,
        });
        self.activity.truncate(64);
    }

    fn _select_peer(&mut self, identity: Option<&str>) {
        if !self.discovery_ready() {
            return;
        }
        let selection = _selection(Selection {
            position: self
                .discovered()
                .position(|peer| Some(peer._identity()) == identity),
            count: self.discovered().count(),
            previous: self.devices.selected(),
        });
        self.devices.select(selection);
    }

    fn _select_device(&self) -> Option<String> {
        if let Some(preferred) = &self._preferred {
            return self
                .snapshot
                .devices
                .iter()
                .find(|device| &device.name == preferred)
                .map(|device| device.path.clone());
        }
        if let Some(path) = &self.device_path
            && self
                .snapshot
                .devices
                .iter()
                .any(|device| &device.path == path)
        {
            return Some(path.clone());
        }
        self.snapshot
            .devices
            .iter()
            .find(|device| self.snapshot.connected(device).is_some())
            .or_else(|| self.snapshot.devices.first())
            .map(|device| device.path.clone())
    }
}

#[derive(Clone, Copy)]
enum Activity<'a> {
    Info(&'a str),
    Error(&'a str),
}

#[derive(Clone, Copy)]
struct Selection {
    position: Option<usize>,
    count: usize,
    previous: Option<usize>,
}

fn _same(
    network: &Network,
    old: Option<&(String, Security)>,
) -> bool {
    old.is_some_and(|(name, kind)| {
        network.name == *name && network.security == *kind
    })
}

fn _selection(selection: Selection) -> Option<usize> {
    if selection.count == 0 {
        None
    } else {
        Some(selection.position.unwrap_or_else(|| {
            selection
                .previous
                .unwrap_or(0)
                .min(selection.count.saturating_sub(1))
        }))
    }
}
