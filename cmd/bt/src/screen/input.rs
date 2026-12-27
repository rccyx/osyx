use super::{Dialog, Error, SCAN_SECONDS, Screen};
use crate::operation::{self, Action, Change};
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind,
};
use tui::Movement;

impl Screen {
    // true once the screen should close
    pub(super) fn _event(
        &mut self,
        event: Event,
    ) -> Result<bool, Error> {
        match event {
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                self._press(key)
            }
            Event::Paste(text) => {
                self._paste(&text);
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    fn _press(&mut self, key: KeyEvent) -> Result<bool, Error> {
        if tui::is_interrupt(key) {
            return Ok(true);
        }
        if self._dialog.is_none() {
            return self._key(key);
        }
        self._dialog_key(key)?;
        Ok(false)
    }

    fn _paste(&mut self, text: &str) {
        if let Some(
            Dialog::Rename { value, .. } | Dialog::Pair { value, .. },
        ) = &mut self._dialog
        {
            tui::append_paste(value, text);
        }
    }

    fn _key(&mut self, key: KeyEvent) -> Result<bool, Error> {
        match key.code {
            KeyCode::Char('q') => return Ok(true),
            KeyCode::Esc => {
                self._pending = None;
                self._worker.cancel();
            }
            KeyCode::Tab
            | KeyCode::BackTab
            | KeyCode::Left
            | KeyCode::Right => self._tab(),
            KeyCode::Up | KeyCode::Char('k') => self._move(false),
            KeyCode::Down | KeyCode::Char('j') => self._move(true),
            KeyCode::Char('r') => {
                self._request(Action::Scan(SCAN_SECONDS))?;
            }
            KeyCode::Char('p') => self._power()?,
            KeyCode::Char('d') => self._change(Change::Disconnect)?,
            KeyCode::Char('i') => self._change(Change::Info)?,
            KeyCode::Char('a') => {
                self._dialog = Some(Dialog::Settings);
            }
            KeyCode::Enter | KeyCode::Char('t' | 'b' | 'f' | 'e') => {
                self._device_key(key.code)?;
            }
            _ => {}
        }
        Ok(false)
    }

    // keys that act on the selected device do nothing without one
    fn _device_key(&mut self, code: KeyCode) -> Result<(), Error> {
        let Some(device) = self._selected() else {
            return Ok(());
        };
        let change = match code {
            KeyCode::Char('t') => {
                Change::Trust(!device.security.trusted)
            }
            KeyCode::Char('b') => {
                Change::Block(!device.security.blocked)
            }
            KeyCode::Char('f') => {
                let dialog = Dialog::Forget {
                    target: device.target.clone(),
                    name: device.name.clone(),
                };
                self._dialog = Some(dialog);
                return Ok(());
            }
            KeyCode::Char('e') => {
                let dialog = Dialog::Rename {
                    target: device.target.clone(),
                    value: device.name.clone(),
                };
                self._dialog = Some(dialog);
                return Ok(());
            }
            _ => operation::toggle(device),
        };
        self._change(change)
    }

    fn _power(&mut self) -> Result<(), Error> {
        let Some(adapter) = self._adapter() else {
            return Ok(());
        };
        let action = Action::Power(!adapter.powered);
        self._request(action)
    }

    fn _move(&mut self, forward: bool) {
        let count = self._rows().len();
        tui::navigate(
            &mut self._list,
            Movement {
                count,
                forward,
                wrap: true,
            },
        );
    }

    // Esc closes any dialog, and on a pairing prompt it also cancels
    // the pairing
    fn _dialog_key(&mut self, key: KeyEvent) -> Result<(), Error> {
        if key.code == KeyCode::Esc {
            self._close();
            return Ok(());
        }
        match &mut self._dialog {
            Some(Dialog::Settings) => self._settings_key(key),
            Some(Dialog::Forget { .. }) => self._forget_key(key.code),
            Some(Dialog::Rename { value, .. })
                if key.code != KeyCode::Enter =>
            {
                _edit(value, key);
                Ok(())
            }
            Some(Dialog::Rename { .. }) => self._rename(),
            Some(Dialog::Pair { .. }) => {
                self._pair_key(key);
                Ok(())
            }
            None => Ok(()),
        }
    }

    fn _close(&mut self) {
        let closed = self._dialog.take();
        if matches!(closed, Some(Dialog::Pair { .. })) {
            self._worker.cancel();
        }
    }

    fn _forget_key(&mut self, code: KeyCode) -> Result<(), Error> {
        if code == KeyCode::Char('n') {
            self._dialog = None;
        }
        if code != KeyCode::Char('y') {
            return Ok(());
        }
        let Some(Dialog::Forget { target, .. }) = self._dialog.take()
        else {
            return Ok(());
        };
        self._request(Action::Device {
            target,
            change: Change::Forget,
        })
    }

    fn _rename(&mut self) -> Result<(), Error> {
        let Some(Dialog::Rename { target, value }) =
            self._dialog.take()
        else {
            return Ok(());
        };
        self._request(Action::Device {
            target,
            change: Change::Rename(value),
        })
    }

    // a prompt without a reply channel only shows a code, so keys
    // don't answer it
    fn _pair_key(&mut self, key: KeyEvent) {
        let Some(Dialog::Pair { prompt, value }) = &mut self._dialog
        else {
            return;
        };
        if prompt.reply.is_none() {
            return;
        }
        let answer = if prompt.question.confirmation() {
            _confirmation(key.code)
        } else {
            _typed(value, key)
        };
        let Some(answer) = answer else {
            return;
        };
        let Some(Dialog::Pair { mut prompt, .. }) =
            self._dialog.take()
        else {
            return;
        };
        if let Some(reply) = prompt.reply.take() {
            let _answered = reply.send(answer);
        }
    }

    // the settings dialog stays open while its keys change the adapter
    fn _settings_key(&mut self, key: KeyEvent) -> Result<(), Error> {
        let Some(adapter) = self._adapter() else {
            return Ok(());
        };
        let visibility = &adapter.visibility;
        let action = match key.code {
            KeyCode::Char('p') => Action::Power(!adapter.powered),
            KeyCode::Char('d') => {
                Action::Discoverable(!visibility.discoverable)
            }
            KeyCode::Char('i') => {
                Action::Pairable(!visibility.pairable)
            }
            KeyCode::Char('a') | KeyCode::Right | KeyCode::Left => {
                self._cycle_adapter();
                return Ok(());
            }
            _ => return Ok(()),
        };
        self._request(action)
    }
}

// y answers yes, and n or Enter answer no
fn _confirmation(code: KeyCode) -> Option<String> {
    match code {
        KeyCode::Char('y' | 'Y') => Some("yes".into()),
        KeyCode::Char('n' | 'N') | KeyCode::Enter => {
            Some("no".into())
        }
        _ => None,
    }
}

// Enter submits the typed value and any other key edits it
fn _typed(value: &mut String, key: KeyEvent) -> Option<String> {
    if key.code == KeyCode::Enter {
        return Some(std::mem::take(value));
    }
    _edit(value, key);
    None
}

fn _edit(value: &mut String, key: KeyEvent) {
    match key.code {
        KeyCode::Backspace => {
            value.pop();
        }
        KeyCode::Char(ch) if !ch.is_control() => value.push(ch),
        _ => {}
    }
}
