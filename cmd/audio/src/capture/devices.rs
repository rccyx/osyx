use super::{Error, error::EnumerateSnafu};
use crate::backend::Backend;
use pulse::{
    callbacks::ListResult,
    context::introspect::{SinkInfo, SourceInfo},
};
use snafu::ensure;
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Copy)]
pub enum DeviceKind {
    Microphone,
    Desktop,
}

pub struct Device {
    pub name: String,
    pub label: String,
    pub muted: bool,
}

#[derive(Default)]
struct Listing {
    _devices: Vec<Device>,
    _complete: bool,
}

pub fn devices(kind: DeviceKind) -> Result<Vec<Device>, Error> {
    let mut backend = Backend::connect("record devices")?;
    let listing = Rc::new(RefCell::new(Listing::default()));
    let reply = Rc::clone(&listing);
    match kind {
        DeviceKind::Microphone => {
            let operation = backend
                .context
                .introspect()
                .get_source_info_list(move |entry| {
                    let entry = _convert(&entry, _microphone);
                    reply.borrow_mut()._accept(entry);
                });
            backend.wait(operation)?;
        }
        DeviceKind::Desktop => {
            let operation = backend
                .context
                .introspect()
                .get_sink_info_list(move |entry| {
                    let entry = _convert(&entry, _desktop);
                    reply.borrow_mut()._accept(entry);
                });
            backend.wait(operation)?;
        }
    }
    let mut listing = listing.take();
    ensure!(listing._complete, EnumerateSnafu);
    listing._devices.sort_by(|a, b| {
        a.label.cmp(&b.label).then_with(|| a.name.cmp(&b.name))
    });
    Ok(listing._devices)
}

impl Listing {
    fn _accept(&mut self, entry: ListResult<Option<Device>>) {
        match entry {
            ListResult::Item(device) => self._devices.extend(device),
            ListResult::End => self._complete = true,
            ListResult::Error => self._complete = false,
        }
    }
}

fn _convert<T>(
    entry: &ListResult<&T>,
    convert: impl FnOnce(&T) -> Option<Device>,
) -> ListResult<Option<Device>> {
    match entry {
        ListResult::Item(info) => ListResult::Item(convert(info)),
        ListResult::End => ListResult::End,
        ListResult::Error => ListResult::Error,
    }
}

fn _microphone(info: &SourceInfo<'_>) -> Option<Device> {
    if info.monitor_of_sink.is_some() {
        return None;
    }
    let name = info.name.as_deref()?;
    Some(Device {
        name: name.to_owned(),
        label: info
            .description
            .as_deref()
            .filter(|value| !value.is_empty())
            .unwrap_or(name)
            .to_owned(),
        muted: info.mute,
    })
}

fn _desktop(info: &SinkInfo<'_>) -> Option<Device> {
    info.monitor_source_name.as_deref()?;
    let name = info.name.as_deref()?;
    Some(Device {
        name: name.to_owned(),
        label: info
            .description
            .as_deref()
            .filter(|value| !value.is_empty())
            .unwrap_or(name)
            .to_owned(),
        muted: info.mute,
    })
}
