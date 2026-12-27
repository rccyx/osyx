use crate::power::{self, Battery, Snapshot};
use tui::Movement;

#[derive(Default)]
pub(super) struct State {
    pub snapshot: Snapshot,
    pub selected: usize,
    pub error: Option<String>,
    pub help: bool,
    pub tick: u16,
}

impl State {
    pub fn battery(&self) -> Option<&Battery> {
        self.snapshot.batteries.get(self.selected)
    }

    pub fn observe(
        &mut self,
        reading: Result<Snapshot, power::Error>,
    ) {
        let snapshot = match reading {
            Ok(snapshot) => snapshot,
            Err(error) => {
                self.error = Some(tui::error_chain(&error));
                return;
            }
        };
        let id = self.battery().map(|battery| battery.id.clone());
        self.selected = id
            .and_then(|id| {
                snapshot
                    .batteries
                    .iter()
                    .position(|battery| battery.id == id)
            })
            .unwrap_or(0);
        self.snapshot = snapshot;
        self.error = None;
    }

    pub const fn navigate(&mut self, forward: bool) {
        let movement = Movement {
            count: self.snapshot.batteries.len(),
            forward,
            wrap: true,
        };
        if let Some(index) = movement.index(self.selected) {
            self.selected = index;
        }
    }
}
