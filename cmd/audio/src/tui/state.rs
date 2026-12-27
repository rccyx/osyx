use crate::model::{Action, Controls, Recording, Snapshot, Target};
use ratatui::widgets::ListState;
use tui::Movement;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Section {
    Outputs,
    Inputs,
    Applications,
}

pub(super) struct OptionRow {
    pub label: String,
    pub action: Action,
    pub available: bool,
}

pub(super) enum Popup {
    Choices {
        title: String,
        rows: Vec<OptionRow>,
        selection: ListState,
    },
    Cards(ListState),
    Text(String),
}

pub(super) struct State {
    pub snapshot: Snapshot,
    pub section: Section,
    pub selections: [ListState; 3],
    pub popup: Option<Popup>,
    pub message: String,
    pub error: bool,
    pub connected: bool,
    pub busy: bool,
    pub recording: Recording,
}

impl State {
    pub fn new() -> Self {
        Self {
            snapshot: Snapshot::default(),
            section: Section::Outputs,
            selections: std::array::from_fn(|_| ListState::default()),
            popup: None,
            message: "Connecting to audio server…".into(),
            error: false,
            connected: false,
            busy: false,
            recording: Recording::default(),
        }
    }

    pub fn selected(&self) -> Option<&Controls> {
        let index = self.selection().selected()?;
        match self.section {
            Section::Outputs => self
                .snapshot
                .outputs
                .get(index)
                .map(|device| &device.controls),
            Section::Inputs => self
                .snapshot
                .inputs
                .get(index)
                .map(|device| &device.controls),
            Section::Applications => self
                .snapshot
                .applications
                .get(index)
                .map(|app| &app.controls),
        }
    }

    pub fn selection(&self) -> &ListState {
        self.selections
            .get(self.section.index())
            .unwrap_or_else(|| unreachable!())
    }

    pub fn navigate(&mut self, forward: bool) {
        let count = self.count(self.section);
        if let Some(selection) =
            self.selections.get_mut(self.section.index())
        {
            tui::navigate(
                selection,
                Movement {
                    count,
                    forward,
                    wrap: true,
                },
            );
        }
    }

    pub fn replace(&mut self, snapshot: Snapshot) {
        let targets: Vec<Option<Target>> = Section::ALL
            .iter()
            .map(|section| {
                let index = self
                    .selections
                    .get(section.index())?
                    .selected()?;
                self._targets(*section).get(index).copied()
            })
            .collect();
        self.snapshot = snapshot;
        let rows: Vec<Option<usize>> = Section::ALL
            .into_iter()
            .zip(targets)
            .map(|(section, target)| {
                _position(&self._targets(section), target)
            })
            .collect();
        for (selection, row) in self.selections.iter_mut().zip(rows) {
            selection.select(row);
        }
        self.connected = true;
    }

    pub fn count(&self, section: Section) -> usize {
        self._targets(section).len()
    }

    pub fn message(&mut self, result: Result<String, String>) {
        let (text, error) = match result {
            Ok(text) => (text, false),
            Err(text) => (text, true),
        };
        self.message =
            text.chars().filter(|c| !c.is_control()).collect();
        self.error = error;
    }

    fn _targets(&self, section: Section) -> Vec<Target> {
        match section {
            Section::Outputs => self
                .snapshot
                .outputs
                .iter()
                .map(|d| d.controls.target)
                .collect(),
            Section::Inputs => self
                .snapshot
                .inputs
                .iter()
                .map(|d| d.controls.target)
                .collect(),
            Section::Applications => self
                .snapshot
                .applications
                .iter()
                .map(|a| a.controls.target)
                .collect(),
        }
    }
}

impl Section {
    pub const ALL: [Self; 3] =
        [Self::Outputs, Self::Inputs, Self::Applications];

    pub const fn index(self) -> usize {
        match self {
            Self::Outputs => 0,
            Self::Inputs => 1,
            Self::Applications => 2,
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Outputs => Self::Inputs,
            Self::Inputs => Self::Applications,
            Self::Applications => Self::Outputs,
        }
    }
}

// the same object stays selected, a vanished one falls back to the top
fn _position(
    rows: &[Target],
    target: Option<Target>,
) -> Option<usize> {
    target
        .and_then(|target| rows.iter().position(|row| *row == target))
        .or_else(|| (!rows.is_empty()).then_some(0))
}
