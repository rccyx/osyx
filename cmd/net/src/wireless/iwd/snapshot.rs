use super::error::{CallSnafu, Error};
use crate::{
    model::{
        Device, Diagnostics, Known, Link, LinkState, Network,
        Observed, Reading, Security, Signal, Snapshot,
    },
    wireless::bus::{
        self, Bus, DEVICE, DIAGNOSTIC, Interfaces, KNOWN, NETWORK,
        Object, Properties, STATION,
    },
};
use snafu::ResultExt;
use std::collections::HashMap;
use zbus::OwnedObjectPath;

#[derive(Clone, Copy)]
struct DeviceObject<'a> {
    path: &'a str,
    properties: &'a Properties,
    interfaces: &'a Interfaces,
}

#[derive(Clone, Copy)]
struct Entry<'a> {
    path: &'a str,
    interfaces: &'a Interfaces,
}

struct Readings<'a> {
    device: &'a Device,
    link: &'a mut Link,
    networks: &'a mut [Network],
}

pub(in crate::wireless) async fn read(
    bus: &Bus,
) -> Result<Snapshot, Error> {
    let objects = bus.objects().await?;
    let mut snapshot = Snapshot::default();
    for (path, interfaces) in &objects {
        let entry = Entry {
            path: path.as_str(),
            interfaces,
        };
        _collect(&mut snapshot, entry)?;
    }
    let Snapshot {
        devices,
        networks,
        links,
        ..
    } = &mut snapshot;
    for (device, link) in devices.iter().zip(links.iter_mut()) {
        _mark_connected(networks, link);
        _readings(
            bus,
            Readings {
                device,
                link,
                networks: networks.as_mut_slice(),
            },
        )
        .await;
    }
    Ok(snapshot)
}

fn _collect(
    snapshot: &mut Snapshot,
    entry: Entry<'_>,
) -> Result<(), Error> {
    let Entry { path, interfaces } = entry;
    if let Some(properties) = interfaces.get(DEVICE) {
        let device = _device(DeviceObject {
            path,
            properties,
            interfaces,
        })?;
        snapshot.links.push(_link(&device, interfaces)?);
        snapshot.devices.push(device);
    }
    if let Some(properties) = interfaces.get(KNOWN) {
        snapshot.known.push(_known(path, properties)?);
    }
    if let Some(properties) = interfaces.get(NETWORK) {
        snapshot.networks.push(_network(path, properties)?);
    }
    Ok(())
}

fn _mark_connected(networks: &mut [Network], link: &Link) {
    let Some(path) = link.connected.as_deref() else {
        return;
    };
    if !link.state.is_connected() {
        return;
    }
    if let Some(network) =
        networks.iter_mut().find(|network| network.path == path)
    {
        network.connected = true;
    }
}

async fn _readings(bus: &Bus, readings: Readings<'_>) {
    let Readings {
        device,
        link,
        networks,
    } = readings;
    if device.station && device.powered {
        let signals = link.note(Observed {
            reading: Reading::Signals,
            result: _signals(bus, device).await,
        });
        for network in networks
            .iter_mut()
            .filter(|network| network.device == device.path)
        {
            network.signal = signals
                .as_ref()
                .and_then(|signals| signals.get(&network.path))
                .copied()
                .map(Signal::Dbm);
        }
    }
    if link.connected.is_some() {
        link.diagnostics = link.note(Observed {
            reading: Reading::Diagnostics,
            result: _diagnostics(bus, device).await,
        });
    }
}

fn _device(object: DeviceObject<'_>) -> Result<Device, Error> {
    let DeviceObject {
        path,
        properties,
        interfaces,
    } = object;
    Ok(Device {
        path: path.to_owned(),
        name: bus::required(properties, "Name")?,
        address: bus::required(properties, "Address")?,
        powered: bus::required(properties, "Powered")?,
        mode: bus::required(properties, "Mode")?,
        station: interfaces.contains_key(STATION),
    })
}

fn _network(
    path: &str,
    properties: &Properties,
) -> Result<Network, Error> {
    let device: OwnedObjectPath =
        bus::required(properties, "Device")?;
    let security: String = bus::required(properties, "Type")?;
    Ok(Network {
        path: path.to_owned(),
        device: device.as_str().to_owned(),
        name: bus::required(properties, "Name")?,
        security: Security::parse(&security),
        connected: false,
        known: bus::object_path(properties, "KnownNetwork")?,
        signal: None,
    })
}

fn _known(
    path: &str,
    properties: &Properties,
) -> Result<Known, Error> {
    let security: String = bus::required(properties, "Type")?;
    Ok(Known {
        path: path.to_owned(),
        name: bus::required(properties, "Name")?,
        security: Security::parse(&security),
        hidden: bus::required(properties, "Hidden")?,
        autoconnect: bus::required(properties, "AutoConnect")?,
        last_connected: bus::optional(
            properties,
            "LastConnectedTime",
        )?,
    })
}

fn _link(
    device: &Device,
    interfaces: &Interfaces,
) -> Result<Link, Error> {
    let station = interfaces.get(STATION);
    let state = match station {
        _ if !device.powered => LinkState::Off,
        Some(station) => LinkState::parse(&bus::required::<String>(
            station, "State",
        )?),
        None => LinkState::Other(device.mode.clone()),
    };
    let mut link = Link::new(device.path.clone(), state);
    if let Some(station) = station {
        link.scanning = bus::required(station, "Scanning")?;
        link.connected =
            bus::object_path(station, "ConnectedNetwork")?;
    }
    Ok(link)
}

async fn _signals(
    bus: &Bus,
    device: &Device,
) -> Result<HashMap<String, i16>, Error> {
    let proxy = bus
        .proxy(Object {
            path: &device.path,
            interface: STATION,
        })
        .await?;
    let ordered: Vec<(OwnedObjectPath, i16)> = proxy
        .call("GetOrderedNetworks", &())
        .await
        .context(CallSnafu {
            method: "GetOrderedNetworks",
        })?;
    Ok(ordered
        .into_iter()
        .map(|(path, signal)| (path.as_str().to_owned(), signal))
        .collect())
}

async fn _diagnostics(
    bus: &Bus,
    device: &Device,
) -> Result<Diagnostics, Error> {
    let proxy = bus
        .proxy(Object {
            path: &device.path,
            interface: DIAGNOSTIC,
        })
        .await?;
    let properties: Properties = proxy
        .call("GetDiagnostics", &())
        .await
        .context(CallSnafu {
            method: "GetDiagnostics",
        })?;
    Ok(Diagnostics {
        bssid: bus::optional(&properties, "ConnectedBss")?,
        security: bus::optional(&properties, "Security")?,
        frequency: bus::integer(&properties, "Frequency")?,
        rssi: bus::integer(&properties, "RSSI")?,
        average_rssi: bus::integer(&properties, "AverageRSSI")?,
        connected_time: bus::integer(&properties, "ConnectedTime")?,
    })
}
