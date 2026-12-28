mod action;
mod operation;
mod picker;

use super::Error;
use crate::{
    hardware::Device,
    image::Progress,
    storage::{Block, Format, Storage, Table, Target},
};
use ratatui::widgets::ListState;
use std::path::PathBuf;
use tui::TextBox;

pub use action::Selected;
pub use picker::{Entry, Kind, Picker, Purpose};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Storage,
    Devices,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Browse,
    Mount,
    MountReadOnly,
    Unmount,
    Eject,
    Flash,
    Backup,
    Format,
    Prepare,
}

#[derive(Clone, Debug)]
pub enum Operation {
    Browse,
    Mount(bool),
    Unmount,
    Eject,
    Flash(PathBuf),
    Backup(PathBuf),
    Format {
        fs: Format,
        label: String,
    },
    Prepare {
        fs: Format,
        table: Table,
        label: String,
    },
}

#[derive(Clone, Debug)]
pub struct Request {
    pub target: Block,
    pub operation: Operation,
}

pub enum Effect {
    None,
    Quit,
    Run(Box<Request>),
    Cancel,
}

pub enum Popup {
    Actions(Box<Menu>),
    Path(Box<PathForm>),
    Format(Box<FormatForm>),
    Confirm(Box<Confirmation>),
    Search,
}

pub struct Menu {
    pub target: Block,
    pub actions: Vec<Action>,
    pub cursor: usize,
}

pub struct PathForm {
    pub target: Block,
    pub action: Action,
    pub picker: Picker,
}

pub struct FormatForm {
    pub target: Block,
    pub prepare: bool,
    pub fs: Format,
    pub table: Table,
    pub label: TextBox,
    pub field: usize,
}

pub struct Confirmation {
    pub request: Request,
    pub typed: TextBox,
}

pub struct State {
    pub storage: Storage,
    pub devices: Vec<Device>,
    pub tab: Tab,
    pub tree: bool,
    pub icons: bool,
    pub cursor: ListState,
    pub search: TextBox,
    pub popup: Option<Popup>,
    pub message: String,
    pub storage_ok: bool,
    pub busy: Option<String>,
    pub progress: Option<Progress>,
}

const READING: &str = "Reading USB devices…";

impl State {
    pub fn new(icons: bool) -> Self {
        Self {
            storage: Storage::default(),
            devices: Vec::new(),
            tab: Tab::Storage,
            tree: false,
            icons,
            cursor: ListState::default(),
            search: TextBox::default(),
            popup: None,
            message: READING.into(),
            storage_ok: false,
            busy: None,
            progress: None,
        }
    }

    pub fn rows(&self) -> Vec<Target> {
        self.storage
            .rows()
            .into_iter()
            .filter(|row| self._row_matches(row))
            .collect()
    }

    pub fn drive_name(&self, target: &Block) -> String {
        self.storage
            .drives
            .iter()
            .find(|drive| drive.block.device == target.device)
            .map_or_else(|| target.name(), |drive| drive.name.clone())
    }

    pub fn visible_devices(&self) -> Vec<&Device> {
        self.devices
            .iter()
            .filter(|device| {
                (self.tree || !device.root)
                    && self._matches(&format!(
                        "{} {}",
                        device.id, device.name
                    ))
            })
            .collect()
    }

    pub fn selected(&self) -> Option<Target> {
        self.rows()
            .get(self.cursor.selected().unwrap_or(0))
            .cloned()
    }

    pub fn selected_device(&self) -> Option<&Device> {
        self.visible_devices()
            .get(self.cursor.selected().unwrap_or(0))
            .copied()
    }

    pub fn update_devices(&mut self, devices: Vec<Device>) {
        let selected =
            self.selected_device().map(|device| device.id.clone());
        self.devices = devices;
        if self.tab != Tab::Devices {
            return;
        }
        let position = self
            .visible_devices()
            .iter()
            .position(|device| Some(&device.id) == selected.as_ref());
        self.cursor.select(position.or(Some(0)));
    }

    pub fn update(&mut self, storage: Storage) {
        let old = self.selected();
        let back = !self.storage_ok;
        self.storage = storage;
        self.storage_ok = true;
        if self.tab == Tab::Storage {
            let position = self
                .rows()
                .iter()
                .position(|row| Some(row) == old.as_ref());
            self.cursor.select(position.or(Some(0)));
        }
        if back {
            self.message = "USB devices ready".into();
        }
    }

    pub fn fail(&mut self, error: &Error) {
        self.message = tui::error_chain(error);
    }

    pub fn begin(&mut self, label: Option<&str>) {
        let Some(label) = label else { return };
        self.busy = Some(label.into());
        self.progress = None;
    }

    pub fn navigate(&mut self, forward: bool) {
        let count = if self.tab == Tab::Storage {
            self.rows().len()
        } else {
            self.visible_devices().len()
        };
        tui::navigate(
            &mut self.cursor,
            tui::Movement {
                count,
                forward,
                wrap: true,
            },
        );
    }

    pub fn switch(&mut self) {
        self.tab = if self.tab == Tab::Storage {
            Tab::Devices
        } else {
            Tab::Storage
        };
        self.cursor.select(Some(0));
        self.search.clear();
    }

    fn _row_matches(&self, row: &Target) -> bool {
        let (name, path) = match row {
            Target::Drive(path) => {
                let drive = self.storage.drive(path).ok();
                (drive.map(|drive| drive.name.clone()), path)
            }
            Target::Volume(path) => (
                self.storage.volume(path).ok().map(Block::name),
                path,
            ),
        };
        name.is_some_and(|name| {
            self._matches(&format!("{name} {}", path.display()))
        })
    }

    fn _matches(&self, text: &str) -> bool {
        text.to_lowercase()
            .contains(&self.search.value().to_lowercase())
    }
}
