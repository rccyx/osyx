use crate::{
    agent::Prompt,
    info::Info,
    model::{Adapter, Device, Snapshot, Target},
    operation::{
        Action, Change, Error as OperationError, Outcome, Request,
    },
    worker::{Notice, Worker},
};
use error::PollSnafu;
use ratatui::widgets::ListState;
use rows::{_rows, _selection, Rows, Selection};
use snafu::ResultExt;
use std::{collections::HashSet, time::Duration};
use tui::{Input, Session};

pub use error::Error;

mod dialog;
mod draw;
mod error;
mod input;
mod rows;
mod snapshot;
#[cfg(test)]
#[path = "../../tests/unit/screen.rs"]
mod tests;

const POLL: Duration = Duration::from_millis(100);
const SCAN_SECONDS: u64 = 15;
const BUSY: &str = "Operation in progress (Esc to cancel pairing)";
const SWITCH_BLOCKED: &str =
    "Stop the current operation before switching adapters";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Devices,
    Saved,
}

enum Dialog {
    Settings,
    Forget { target: Target, name: String },
    Rename { target: Target, value: String },
    Pair { prompt: Prompt, value: String },
}

// the info read for one device, kept apart so a refresh for another
// device doesn't land on the wrong one
struct Details {
    path: String,
    info: Info,
}

struct Screen {
    _snapshot: Snapshot,
    _nearby: HashSet<String>,
    _adapter: Option<String>,
    _selector: Option<String>,
    _tab: Tab,
    _list: ListState,
    _dialog: Option<Dialog>,
    _info: Option<Details>,
    _status: String,
    _error: bool,
    _scanning: bool,
    _pending: Option<Request>,
    _initialized: bool,
    _worker: Worker,
}

pub fn run(selector: Option<String>) -> Result<(), Error> {
    let mut screen = Screen {
        _worker: Worker::start()?,
        _snapshot: Snapshot::default(),
        _nearby: HashSet::new(),
        _adapter: None,
        _selector: selector,
        _tab: Tab::Devices,
        _list: ListState::default(),
        _dialog: None,
        _info: None,
        _status: "Opening Bluetooth…".into(),
        _error: false,
        _scanning: false,
        _pending: None,
        _initialized: false,
    };
    let mut session = Session::open(Input::Paste)?;
    let mut redraw = true;
    loop {
        redraw |= screen._drain()?;
        if redraw {
            _draw(&mut session, &mut screen)?;
        }
        let Some(event) = tui::poll_event(POLL).context(PollSnafu)?
        else {
            redraw = false;
            continue;
        };
        if screen._event(event)? {
            return Ok(());
        }
        redraw = true;
    }
}

fn _draw(
    session: &mut Session,
    screen: &mut Screen,
) -> Result<(), Error> {
    session.draw(|frame, theme| {
        draw::render(
            frame,
            tui::Scene {
                state: screen,
                theme,
            },
        );
    })?;
    Ok(())
}

impl Screen {
    fn _adapter(&self) -> Option<&Adapter> {
        self._snapshot
            .adapters
            .iter()
            .find(|a| Some(&a.path) == self._adapter.as_ref())
    }

    fn _rows(&self) -> Vec<&Device> {
        _rows(
            &self._snapshot,
            Rows {
                adapter: self._adapter.as_deref(),
                tab: self._tab,
                nearby: &self._nearby,
            },
        )
    }

    fn _selected(&self) -> Option<&Device> {
        self._rows().into_iter().nth(self._list.selected()?)
    }

    fn _selection(&mut self, previous: Option<&str>) {
        let rows = self._rows();
        let index = _selection(
            &rows,
            Selection {
                previous,
                index: self._list.selected(),
            },
        );
        self._list.select(index);
    }

    // true when a notice changed what's on screen
    fn _drain(&mut self) -> Result<bool, Error> {
        let mut changed = false;
        while let Some(notice) = self._worker.poll()? {
            self._notice(notice)?;
            changed = true;
        }
        Ok(changed)
    }

    fn _notice(&mut self, notice: Notice) -> Result<(), Error> {
        match notice {
            Notice::Snapshot(snapshot) => self._replace(snapshot),
            Notice::Prompt(prompt) => {
                self._dialog = Some(Dialog::Pair {
                    prompt,
                    value: String::new(),
                });
                Ok(())
            }
            Notice::DismissPrompt => {
                self._dismiss();
                Ok(())
            }
            Notice::Finished(outcome) => self._complete(outcome),
            Notice::Unavailable(error) => Err(error.into()),
        }
    }

    fn _dismiss(&mut self) {
        if matches!(self._dialog, Some(Dialog::Pair { .. })) {
            self._dialog = None;
        }
    }

    // a request queued behind a scan starts once the scan stops
    fn _complete(
        &mut self,
        outcome: Result<Outcome, OperationError>,
    ) -> Result<(), Error> {
        self._scanning = false;
        self._dismiss();
        self._finished(outcome);
        let Some(request) = self._pending.take() else {
            return Ok(());
        };
        self._submit(request)
    }

    fn _finished(
        &mut self,
        outcome: Result<Outcome, OperationError>,
    ) {
        self._error = outcome.is_err();
        self._status = match outcome {
            Ok(Outcome::Done) => "Ready".into(),
            Ok(Outcome::Scan(devices)) => {
                let previous =
                    self._selected().map(|d| d.target.path.clone());
                self._nearby.extend(
                    devices.into_iter().map(|d| d.target.path),
                );
                self._selection(previous.as_deref());
                "Scan complete".into()
            }
            Ok(Outcome::Info(info)) => {
                self._info = self
                    ._info
                    .take()
                    .map(|details| Details { info, ..details });
                "Device information refreshed".into()
            }
            Err(error) => tui::error_chain(&error),
        };
    }

    fn _request(&mut self, action: Action) -> Result<(), Error> {
        let Some(adapter) = self._adapter.clone() else {
            self._status = "No Bluetooth adapter".into();
            self._error = true;
            return Ok(());
        };
        let request = Request { adapter, action };
        if self._worker.busy() {
            self._busy(request);
            return Ok(());
        }
        self._submit(request)
    }

    // a scan gives way to any other request, which runs once the scan
    // stops, but other operations have to finish or be canceled
    fn _busy(&mut self, request: Request) {
        if !self._scanning {
            self._status = BUSY.into();
            return;
        }
        self._worker.cancel();
        if !matches!(request.action, Action::Scan(_)) {
            self._pending = Some(request);
        }
        self._status = "Stopping scan…".into();
    }

    fn _submit(&mut self, request: Request) -> Result<(), Error> {
        self._scanning = matches!(&request.action, Action::Scan(_));
        if self._scanning {
            self._nearby.clear();
        }
        if let Action::Device {
            target,
            change: Change::Info,
        } = &request.action
        {
            self._info = Some(Details {
                path: target.path.clone(),
                info: Info::default(),
            });
        }
        self._error = false;
        self._status = if self._scanning {
            "Scanning…"
        } else {
            "Working…"
        }
        .into();
        Ok(self._worker.submit(request)?)
    }

    fn _change(&mut self, change: Change) -> Result<(), Error> {
        if let Some(device) = self._selected() {
            let target = device.target.clone();
            self._request(Action::Device { target, change })?;
        }
        Ok(())
    }

    fn _tab(&mut self) {
        self._tab = if self._tab == Tab::Devices {
            Tab::Saved
        } else {
            Tab::Devices
        };
        self._list = ListState::default();
        self._selection(None);
    }

    fn _cycle_adapter(&mut self) {
        if self._worker.busy() {
            self._status = SWITCH_BLOCKED.into();
            return;
        }
        let adapters = &self._snapshot.adapters;
        let next = adapters
            .iter()
            .skip_while(|a| Some(&a.path) != self._adapter.as_ref())
            .nth(1)
            .or_else(|| adapters.first());
        self._adapter = next.map(|a| a.path.clone());
        self._nearby.clear();
        self._selector = None;
        self._list = ListState::default();
        self._selection(None);
    }
}
