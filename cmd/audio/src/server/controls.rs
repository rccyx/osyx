use super::{
    Error, Server,
    commands::Callback,
    error::{GoneSnafu, NotWritableSnafu, VolumeRangeSnafu},
};
use crate::model::Target;
use pulse::{
    context::introspect::Introspector,
    operation::Operation,
    volume::{ChannelVolumes, Volume},
};
use snafu::{OptionExt, ensure};

#[derive(Clone, Copy)]
pub(super) struct VolumeChange {
    pub target: Target,
    pub percent: u32,
}

#[derive(Clone, Copy)]
pub(super) struct MuteChange {
    pub target: Target,
    pub muted: bool,
}

// one pulse call for whichever kind of object the target is
struct Call<T> {
    target: Target,
    value: T,
    callback: Callback,
}

type Done = Operation<dyn FnMut(bool)>;

impl Server {
    pub(super) fn volume(
        &mut self,
        change: VolumeChange,
    ) -> Result<(), Error> {
        let VolumeChange { target, percent } = change;
        ensure!(percent <= 150, VolumeRangeSnafu);
        let controls =
            self._snapshot.controls(target).context(GoneSnafu)?;
        ensure!(controls.writable, NotWritableSnafu);
        let mut volume =
            *self._volumes.get(&target).context(GoneSnafu)?;
        volume.scale(Volume(
            Volume::NORMAL.0.saturating_mul(percent) / 100,
        ));
        self.command(|context, callback| {
            let value = &volume;
            _set_volume(
                context.introspect(),
                Call {
                    target,
                    value,
                    callback,
                },
            )
        })
    }

    pub(super) fn mute(
        &mut self,
        change: MuteChange,
    ) -> Result<(), Error> {
        let MuteChange { target, muted } = change;
        ensure!(self._snapshot.controls(target).is_some(), GoneSnafu);
        self.command(|context, callback| {
            _set_mute(
                context.introspect(),
                Call {
                    target,
                    value: muted,
                    callback,
                },
            )
        })
    }
}

fn _set_volume(
    mut audio: Introspector,
    call: Call<&ChannelVolumes>,
) -> Done {
    let Call {
        target,
        value,
        callback,
    } = call;
    let (id, callback) = (target.id(), Some(callback));
    match target {
        Target::Output(_) => {
            audio.set_sink_volume_by_index(id, value, callback)
        }
        Target::Input(_) => {
            audio.set_source_volume_by_index(id, value, callback)
        }
        Target::Playback(_) => {
            audio.set_sink_input_volume(id, value, callback)
        }
        Target::Capture(_) => {
            audio.set_source_output_volume(id, value, callback)
        }
    }
}

fn _set_mute(mut audio: Introspector, call: Call<bool>) -> Done {
    let Call {
        target,
        value,
        callback,
    } = call;
    let (id, callback) = (target.id(), Some(callback));
    match target {
        Target::Output(_) => {
            audio.set_sink_mute_by_index(id, value, callback)
        }
        Target::Input(_) => {
            audio.set_source_mute_by_index(id, value, callback)
        }
        Target::Playback(_) => {
            audio.set_sink_input_mute(id, value, callback)
        }
        Target::Capture(_) => {
            audio.set_source_output_mute(id, value, callback)
        }
    }
}
