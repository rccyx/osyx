use super::devices;
use crate::model::{Application, Target};
use pulse::{
    context::introspect::{SinkInputInfo, SourceOutputInfo},
    proplist::Proplist,
    volume::ChannelVolumes,
};

pub(super) fn playback(
    info: &SinkInputInfo<'_>,
) -> Option<(Application, ChannelVolumes)> {
    if info.proplist.get_str("application.name").as_deref()
        == Some("audio")
    {
        return None;
    }
    let mut controls = devices::controls(devices::ControlInfo {
        target: Target::Playback(info.index),
        label: _label(&info.proplist, info.name.as_deref()),
        volume: info.volume,
        muted: info.mute,
    });
    controls.volume =
        info.has_volume.then_some(controls.volume).flatten();
    controls.writable = info.has_volume && info.volume_writable;
    Some((
        Application {
            controls,
            device: info.sink,
            media: devices::label(info.name.as_deref(), ""),
            paused: info.corked,
        },
        info.volume,
    ))
}

pub(super) fn capture(
    info: &SourceOutputInfo<'_>,
) -> Option<(Application, ChannelVolumes)> {
    if info.proplist.get_str("application.name").as_deref()
        == Some("audio")
    {
        return None;
    }
    let mut controls = devices::controls(devices::ControlInfo {
        target: Target::Capture(info.index),
        label: _label(&info.proplist, info.name.as_deref()),
        volume: info.volume,
        muted: info.mute,
    });
    controls.volume =
        info.has_volume.then_some(controls.volume).flatten();
    controls.writable = info.has_volume && info.volume_writable;
    Some((
        Application {
            controls,
            device: info.source,
            media: devices::label(info.name.as_deref(), ""),
            paused: info.corked,
        },
        info.volume,
    ))
}

fn _label(properties: &Proplist, name: Option<&str>) -> String {
    let application = properties
        .get_str("application.name")
        .or_else(|| properties.get_str("application.process.binary"));
    devices::label(application.as_deref().or(name), "Unnamed stream")
}
