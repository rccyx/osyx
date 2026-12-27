use super::{Error, Server, devices, error::ListSnafu, streams};
use crate::model::{Device, Snapshot};
use pulse::{
    callbacks::ListResult, operation::Operation,
    volume::ChannelVolumes,
};
use snafu::IntoError;
use std::{cell::RefCell, rc::Rc};

struct DeviceRows<'a> {
    devices: Vec<(Device, ChannelVolumes)>,
    default: Option<&'a str>,
}

struct Listing<T> {
    _rows: Vec<T>,
    _failed: bool,
}

struct Query<'a, T, F: ?Sized> {
    operation: Operation<F>,
    rows: &'a RefCell<Listing<T>>,
}

struct Reply<'a, I, F> {
    item: ListResult<&'a I>,
    convert: F,
}

macro_rules! _rows {
    ($server:ident, $query:ident, $convert:path) => {{
        let rows = Rc::new(RefCell::new(Listing {
            _rows: Vec::new(),
            _failed: false,
        }));
        let reply = Rc::clone(&rows);
        let operation = $server._backend.context.introspect().$query(
            move |item| {
                reply.borrow_mut()._accept(Reply {
                    item,
                    convert: $convert,
                });
            },
        );
        $server._list(Query {
            operation,
            rows: &rows,
        })
    }};
}

impl Server {
    pub fn snapshot(&mut self) -> Result<Snapshot, Error> {
        let defaults = self._backend.defaults()?;
        let server = defaults.server;
        let output = defaults.output;
        let input = defaults.input;
        let outputs =
            _rows!(self, get_sink_info_list, devices::output)?;
        let inputs =
            _rows!(self, get_source_info_list, devices::input)?;
        let mut applications = _rows!(
            self,
            get_sink_input_info_list,
            streams::playback
        )?;
        applications.extend(_rows!(
            self,
            get_source_output_info_list,
            streams::capture
        )?);
        let cards = _rows!(self, get_card_info_list, devices::card)?;
        let mut snapshot = Snapshot {
            server,
            cards,
            ..Snapshot::default()
        };
        self._volumes.clear();
        snapshot.outputs = self._device_rows(DeviceRows {
            devices: outputs,
            default: output.as_deref(),
        });
        snapshot.inputs = self._device_rows(DeviceRows {
            devices: inputs,
            default: input.as_deref(),
        });
        snapshot.applications = applications
            .into_iter()
            .map(|(app, volume)| {
                self._volumes.insert(app.controls.target, volume);
                app
            })
            .collect();
        self._snapshot = snapshot.clone();
        Ok(snapshot)
    }

    fn _device_rows(&mut self, rows: DeviceRows<'_>) -> Vec<Device> {
        let DeviceRows { devices, default } = rows;
        let mut devices: Vec<_> = devices
            .into_iter()
            .map(|(mut device, volume)| {
                device.default =
                    default == Some(device.name.as_str());
                self._volumes.insert(device.controls.target, volume);
                device
            })
            .collect();
        devices.sort_by_key(|device| device.controls.target.id());
        devices
    }

    fn _list<T, F: ?Sized>(
        &mut self,
        query: Query<'_, T, F>,
    ) -> Result<Vec<T>, Error> {
        let Query { operation, rows } = query;
        self._wait(operation)?;
        let mut listing = rows.borrow_mut();
        if listing._failed {
            let errno = self._backend.context.errno();
            return Err(ListSnafu.into_error(errno));
        }
        Ok(std::mem::take(&mut listing._rows))
    }
}

impl<T> Listing<T> {
    fn _accept<I>(
        &mut self,
        reply: Reply<'_, I, impl FnOnce(&I) -> Option<T>>,
    ) {
        let Reply { item, convert } = reply;
        match item {
            ListResult::Item(row) => self._rows.extend(convert(row)),
            ListResult::Error => self._failed = true,
            ListResult::End => (),
        }
    }
}
