use super::{
    Action, Confirmation, Effect, FormatForm, Menu, Operation,
    PathForm, Picker, Popup, Request, State, Tab,
};
use crate::{
    screen::{
        Error,
        error::{DriveGoneSnafu, NoTargetSnafu},
    },
    storage::{Block, BlockKind, Format, Table, Target},
};
use snafu::OptionExt;
use std::{
    env,
    path::{Path, PathBuf},
};
use tui::TextBox;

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
            Action::Flash | Action::Prepare => {
                self._drive_action(Selected { target, action });
                return Effect::None;
            }
            Action::Backup => {
                self._name_backup(target);
                return Effect::None;
            }
            Action::Format => {
                self.popup = Some(_format_form(target, false));
                return Effect::None;
            }
        };
        Effect::Run(Box::new(Request { target, operation }))
    }

    pub fn review(&mut self, request: Request) {
        self.popup = Some(Popup::Confirm(Box::new(Confirmation {
            request,
            typed: TextBox::default(),
        })));
    }

    // from a partition too, both of these replace the whole drive
    fn _drive_action(&mut self, selected: Selected) {
        let Selected { target, action } = selected;
        let drive = if target.kind == BlockKind::Whole {
            Ok(target)
        } else {
            self._parent(&target.device).cloned()
        };
        let target = match drive {
            Ok(target) => target,
            Err(error) => {
                self.message = tui::error_chain(&error);
                return;
            }
        };
        self.popup = Some(if action == Action::Flash {
            Popup::Path(Box::new(PathForm {
                target,
                action,
                picker: Picker::open(_home()),
            }))
        } else {
            _format_form(target, true)
        });
    }

    fn _name_backup(&mut self, target: Block) {
        let name = _file_name(&self.drive_name(&target));
        self.popup = Some(Popup::Path(Box::new(PathForm {
            target,
            action: Action::Backup,
            picker: Picker::save(_home(), &name),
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
            (Action::Eject | Action::Flash, Target::Drive(path)) => {
                Ok(self.storage.drive(&path)?.block.clone())
            }
            (Action::Eject, Target::Volume(path)) => {
                self._parent(&path).cloned()
            }
            (
                Action::Browse
                | Action::Mount
                | Action::Unmount
                | Action::Flash,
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
    // a flashed ISO holds the drive's own partition table, so its
    // partition only goes away with the whole drive
    if block.filesystem == "iso9660" {
        actions.push(Action::Prepare);
    } else if !block.readonly && !block.system {
        actions.push(Action::Format);
    }
    actions.push(Action::Flash);
    actions
}

fn _format_form(target: Block, prepare: bool) -> Popup {
    Popup::Format(Box::new(FormatForm {
        target,
        prepare,
        fs: Format::Exfat,
        table: Table::Gpt,
        label: TextBox::default(),
        field: 0,
    }))
}

fn _home() -> PathBuf {
    env::home_dir().unwrap_or_else(|| "/".into())
}

fn _file_name(drive: &str) -> String {
    let words: Vec<_> = drive
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    format!("{}.img", words.join("-"))
}
