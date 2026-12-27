use super::{Error, SCAN_SECONDS, Screen};
use crate::{model::Snapshot, operation::Action};

impl Screen {
    pub(super) fn _replace(
        &mut self,
        snapshot: Snapshot,
    ) -> Result<(), Error> {
        let previous =
            self._selected().map(|d| d.target.path.clone());
        self._track(&snapshot);
        self._snapshot = snapshot;
        let devices = &self._snapshot.devices;
        self._nearby.retain(|path| {
            devices.iter().any(|d| &d.target.path == path)
        });
        self._choose_adapter()?;
        self._selection(previous.as_deref());
        self._initialize()
    }

    // during a scan a device counts as nearby once it reports a signal
    // or first shows up
    fn _track(&mut self, snapshot: &Snapshot) {
        if !self._scanning {
            return;
        }
        let adapter = self._adapter.as_deref();
        let known = &self._snapshot.devices;
        let nearby = snapshot.devices.iter().filter(|device| {
            Some(device.target.adapter.as_str()) == adapter
                && (device.rssi.is_some()
                    || !known
                        .iter()
                        .any(|old| old.target == device.target))
        });
        self._nearby
            .extend(nearby.map(|device| device.target.path.clone()));
    }

    // an adapter named on the command line has to exist, otherwise any
    // adapter will do
    fn _choose_adapter(&mut self) -> Result<(), Error> {
        if self._adapter().is_some() {
            return Ok(());
        }
        match self._snapshot.adapter(self._selector.as_deref()) {
            Ok(adapter) => self._adapter = Some(adapter.path.clone()),
            Err(error) if self._selector.is_some() => {
                return Err(error.into());
            }
            Err(_) => self._adapter = None,
        }
        Ok(())
    }

    // the first snapshot starts a scan when Bluetooth is already on
    fn _initialize(&mut self) -> Result<(), Error> {
        if self._initialized {
            return Ok(());
        }
        self._initialized = true;
        self._status = "Ready".into();
        if !self._adapter().is_some_and(|a| a.powered) {
            return Ok(());
        }
        self._request(Action::Scan(SCAN_SECONDS))
    }
}
