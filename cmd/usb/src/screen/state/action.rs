use super::{
    Action, Confirmation, Effect, FormatForm, Menu, Operation,
    PathForm, Popup, Request, State, Tab,
};
use crate::{
    screen::{
        Error,
        error::{DriveGoneSnafu, NoTargetSnafu},
    },
    storage::{Block, Format, Table, Target},
};
use snafu::OptionExt;
use std::path::Path;

pub struct Selected {
    pub target: Block,
    pub action: Action,
}

struct Shortcut {
    action: Action,
    row: Target,
}

const DRIVE_ACTIONS: [Action; 4] = [
    Action::Flash,
    Action::Backup,
    Action::Prepare,
    Action::Eject,
];

impl State {
    pub fn menu(&mut self) {
        if !self._ready() {
            return;
        }
        let Some(row) = self.selected() else { return };
        match self._menu(&row) {
            Ok(menu) => {
                self.popup = Some(Popup::Actions(Box::new(menu)));
            }
            Err(error) => self.message = tui::error_chain(&error),
        }
    }

    pub fn shortcut(&mut self, action: Action) -> Effect {
        if !self._ready() {
            return Effect::None;
        }
        let Some(row) = self.selected() else {
            return Effect::None;
        };
        match self._shortcut_target(Shortcut { action, row }) {
            Ok(target) => self.action(Selected { target, action }),
            Err(error) => {
                self.message = tui::error_chain(&error);
                Effect::None
            }
        }
    }

    pub fn action(&mut self, selected: Selected) -> Effect {
        let Selected { target, action } = selected;
        let operation = match action {
            Action::Browse => Operation::Browse,
            Action::Mount => Operation::Mount(false),
            Action::MountReadOnly => Operation::Mount(true),
            Action::Unmount => Operation::Unmount,
            Action::Eject => Operation::Eject,
            Action::Flash | Action::Backup => {
                self.popup = Some(Popup::Path(Box::new(PathForm {
                    target,
                    action,
                    path: String::new(),
                })));
                return Effect::None;
            }
            Action::Format | Action::Prepare => {
                self.popup =
                    Some(Popup::Format(Box::new(FormatForm {
                        target,
                        prepare: action == Action::Prepare,
                        fs: Format::Exfat,
                        table: Table::Gpt,
                        label: String::new(),
                        field: 0,
                    })));
                return Effect::None;
            }
        };
        Effect::Run(Box::new(Request { target, operation }))
    }

    pub fn review(&mut self, request: Request) {
        self.popup = Some(Popup::Confirm(Box::new(Confirmation {
            request,
            typed: String::new(),
        })));
    }

    fn _ready(&self) -> bool {
        self.storage_ok
            && self.busy.is_none()
            && self.tab == Tab::Storage
    }

    fn _menu(&self, row: &Target) -> Result<Menu, Error> {
        let (target, actions) = match row {
            Target::Drive(path) => {
                let drive = self.storage.drive(path)?;
                (drive.block.clone(), DRIVE_ACTIONS.to_vec())
            }
            Target::Volume(path) => {
                let block = self.storage.volume(path)?;
                (block.clone(), _volume_actions(block))
            }
        };
        Ok(Menu {
            target,
            actions,
            cursor: 0,
        })
    }

    fn _shortcut_target(
        &self,
        shortcut: Shortcut,
    ) -> Result<Block, Error> {
        match (shortcut.action, shortcut.row) {
            (Action::Eject, Target::Drive(path)) => {
                Ok(self.storage.drive(&path)?.block.clone())
            }
            (Action::Eject, Target::Volume(path)) => {
                self._parent(&path).cloned()
            }
            (
                Action::Browse | Action::Mount | Action::Unmount,
                Target::Volume(path),
            ) => Ok(self.storage.volume(&path)?.clone()),
            _ => NoTargetSnafu.fail(),
        }
    }

    fn _parent(&self, volume: &Path) -> Result<&Block, Error> {
        self.storage
            .drives
            .iter()
            .find(|drive| {
                drive
                    .volumes
                    .iter()
                    .any(|block| block.device == volume)
            })
            .map(|drive| &drive.block)
            .context(DriveGoneSnafu { device: volume })
    }
}

fn _volume_actions(block: &Block) -> Vec<Action> {
    let mut actions = vec![Action::Browse];
    if block.mounts.is_empty() {
        actions.extend([Action::Mount, Action::MountReadOnly]);
    } else {
        actions.push(Action::Unmount);
    }
    if !block.readonly && !block.system {
        actions.push(Action::Format);
    }
    actions
}
