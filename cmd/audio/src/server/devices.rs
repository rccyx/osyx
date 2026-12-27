use crate::model::{Card, Choice, Controls, Device, Target};
use pulse::{
    context::introspect::{CardInfo, SinkInfo, SourceInfo},
    def::PortAvailable,
    volume::{ChannelVolumes, Volume},
};

pub(super) struct ControlInfo {
    pub target: Target,
    pub label: String,
    pub volume: ChannelVolumes,
    pub muted: bool,
}

pub(super) fn output(
    info: &SinkInfo<'_>,
) -> Option<(Device, ChannelVolumes)> {
    let name = info.name.as_deref()?;
    Some((
        Device {
            controls: controls(ControlInfo {
                target: Target::Output(info.index),
                label: label(info.description.as_deref(), name),
                volume: info.volume,
                muted: info.mute,
            }),
            name: name.into(),
            default: false,
            card: info.card,
            ports: info
                .ports
                .iter()
                .filter_map(|port| {
                    let name = port.name.as_deref()?;
                    Some(Choice {
                        name: name.into(),
                        label: label(
                            port.description.as_deref(),
                            name,
                        ),
                        available: port.available
                            != PortAvailable::No,
                        active: info
                            .active_port
                            .as_ref()
                            .and_then(|p| p.name.as_deref())
                            == Some(name),
                    })
                })
                .collect(),
            details: format!(
                "{name}\n{:?} · {} Hz · {} channels",
                info.state,
                info.sample_spec.rate,
                info.sample_spec.channels
            ),
        },
        info.volume,
    ))
}

pub(super) fn input(
    info: &SourceInfo<'_>,
) -> Option<(Device, ChannelVolumes)> {
    if info.monitor_of_sink.is_some() {
        return None;
    }
    let name = info.name.as_deref()?;
    Some((
        Device {
            controls: controls(ControlInfo {
                target: Target::Input(info.index),
                label: label(info.description.as_deref(), name),
                volume: info.volume,
                muted: info.mute,
            }),
            name: name.into(),
            default: false,
            card: info.card,
            ports: info
                .ports
                .iter()
                .filter_map(|port| {
                    let name = port.name.as_deref()?;
                    Some(Choice {
                        name: name.into(),
                        label: label(
                            port.description.as_deref(),
                            name,
                        ),
                        available: port.available
                            != PortAvailable::No,
                        active: info
                            .active_port
                            .as_ref()
                            .and_then(|p| p.name.as_deref())
                            == Some(name),
                    })
                })
                .collect(),
            details: format!(
                "{name}\n{:?} · {} Hz · {} channels",
                info.state,
                info.sample_spec.rate,
                info.sample_spec.channels
            ),
        },
        info.volume,
    ))
}

pub(super) fn card(info: &CardInfo<'_>) -> Option<Card> {
    let name = info.name.as_deref()?;
    Some(Card {
        id: info.index,
        label: label(
            info.proplist.get_str("device.description").as_deref(),
            name,
        ),
        profiles: info
            .profiles
            .iter()
            .filter_map(|profile| {
                let name = profile.name.as_deref()?;
                Some(Choice {
                    name: name.into(),
                    label: label(
                        profile.description.as_deref(),
                        name,
                    ),
                    available: profile.available,
                    active: info
                        .active_profile
                        .as_ref()
                        .and_then(|p| p.name.as_deref())
                        == Some(name),
                })
            })
            .collect(),
    })
}

pub(super) fn controls(info: ControlInfo) -> Controls {
    let ControlInfo {
        target,
        label,
        volume,
        muted,
    } = info;
    Controls {
        target,
        label,
        volume: Some(
            volume.max().0.saturating_mul(100) / Volume::NORMAL.0,
        ),
        writable: true,
        muted,
    }
}

pub(super) fn label(description: Option<&str>, name: &str) -> String {
    description
        .unwrap_or(name)
        .chars()
        .filter(|c| !c.is_control())
        .collect()
}
