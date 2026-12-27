use super::{
    Device, Known, Link, Network, Security, Snapshot,
    error::{
        AmbiguousSnafu, Error, MultipleInterfacesSnafu,
        NoInterfaceSnafu, UnknownInterfaceSnafu, UnknownSavedSnafu,
    },
};
use snafu::{OptionExt, ensure};

pub struct NetworkTarget<'a> {
    pub device: &'a Device,
    pub ssid: Ssid<'a>,
}

#[derive(Clone, Copy)]
pub struct Ssid<'a> {
    pub name: &'a str,
    pub security: Option<&'a Security>,
}

impl Snapshot {
    pub fn sort(&mut self) {
        self.devices
            .sort_by(|left, right| left.name.cmp(&right.name));
        self.known.sort_by(|left, right| {
            (&left.name, left.security.as_str(), &left.path).cmp(&(
                &right.name,
                right.security.as_str(),
                &right.path,
            ))
        });
        self.networks.sort_by(|left, right| {
            right
                .connected
                .cmp(&left.connected)
                .then_with(|| right.signal.cmp(&left.signal))
                .then_with(|| left.name.cmp(&right.name))
                .then_with(|| left.path.cmp(&right.path))
        });
    }

    pub fn device(
        &self,
        name: Option<&str>,
    ) -> Result<&Device, Error> {
        if let Some(name) = name {
            return self
                .devices
                .iter()
                .find(|device| device.name == name)
                .context(UnknownInterfaceSnafu { name });
        }
        ensure!(self.devices.len() <= 1, MultipleInterfacesSnafu);
        self.devices.first().context(NoInterfaceSnafu)
    }

    pub fn link(&self, device: &Device) -> Option<&Link> {
        self.links.iter().find(|link| link.device == device.path)
    }

    pub fn connected(&self, device: &Device) -> Option<&Network> {
        let link = self.link(device)?;
        if !link.state.is_connected() {
            return None;
        }
        let path = link.connected.as_deref()?;
        self.networks.iter().find(|network| network.path == path)
    }

    pub fn network(
        &self,
        target: &NetworkTarget<'_>,
    ) -> Result<Option<&Network>, Error> {
        let mut matches = self.networks.iter().filter(|network| {
            network.device == target.device.path
                && network.name == target.ssid.name
                && target.ssid._matches(&network.security)
        });
        let network = matches.next();
        ensure!(
            matches.next().is_none(),
            AmbiguousSnafu {
                ssid: target.ssid.name
            }
        );
        Ok(network)
    }

    pub fn profile(&self, network: &Network) -> Option<&Known> {
        self.known
            .iter()
            .find(|known| network.matches_profile(known))
    }

    pub fn saved(&self, target: Ssid<'_>) -> Result<&Known, Error> {
        let mut matches = self.known.iter().filter(|known| {
            known.name == target.name
                && target._matches(&known.security)
        });
        let known = matches
            .next()
            .context(UnknownSavedSnafu { ssid: target.name })?;
        ensure!(
            matches.next().is_none(),
            AmbiguousSnafu { ssid: target.name }
        );
        Ok(known)
    }
}

impl Ssid<'_> {
    fn _matches(&self, security: &Security) -> bool {
        self.security.is_none_or(|kind| security == kind)
    }
}
