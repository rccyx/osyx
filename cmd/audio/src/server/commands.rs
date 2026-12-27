use super::{
    Error, Server,
    controls::{MuteChange, VolumeChange},
    error::{
        CommandSnafu, DestinationGoneSnafu, DeviceGoneSnafu,
        MoveFailedSnafu, NotDeviceSnafu, NotStreamSnafu,
        PortNameSnafu, StreamGoneSnafu,
    },
    recording,
};
use crate::model::{Action, Target};
use pulse::{context::Context, operation::Operation};
use snafu::{IntoError, OptionExt, ensure};
use std::{cell::Cell, rc::Rc};

pub(super) type Callback = Box<dyn FnMut(bool)>;

#[derive(Clone, Copy)]
struct DefaultChange {
    target: Target,
    move_streams: bool,
}

#[derive(Clone, Copy)]
struct Route {
    stream: Target,
    device: u32,
}

#[derive(Clone, Copy)]
struct PortChange<'a> {
    target: Target,
    name: &'a str,
}

#[derive(Clone, Copy)]
struct ProfileChange<'a> {
    card: u32,
    name: &'a str,
}

impl Server {
    pub fn execute(
        &mut self,
        action: Action,
    ) -> Result<String, Error> {
        match action {
            Action::Volume(target, percent) => {
                self.volume(VolumeChange { target, percent })?;
            }
            Action::Mute(target, muted) => {
                self.mute(MuteChange { target, muted })?;
            }
            Action::Default {
                target,
                move_streams,
            } => {
                return self._default(DefaultChange {
                    target,
                    move_streams,
                });
            }
            Action::Move { stream, device } => {
                self._move(Route { stream, device })?;
            }
            Action::Port(target, name) => {
                self._port(PortChange {
                    target,
                    name: &name,
                })?;
            }
            Action::Profile(card, name) => {
                self._profile(ProfileChange { card, name: &name })?;
            }
            Action::Restart => return self._restart(),
            action => return self._test(action),
        }
        self._dirty.set(true);
        Ok("Updated".into())
    }

    pub(super) fn command(
        &mut self,
        call: impl FnOnce(
            &mut Context,
            Callback,
        ) -> Operation<dyn FnMut(bool)>,
    ) -> Result<(), Error> {
        let result = Rc::new(Cell::new(false));
        let reply = Rc::clone(&result);
        let operation = call(
            &mut self._backend.context,
            Box::new(move |ok| reply.set(ok)),
        );
        self._wait(operation)?;
        if !result.get() {
            let errno = self._backend.context.errno();
            return Err(CommandSnafu.into_error(errno));
        }
        Ok(())
    }

    fn _test(&mut self, action: Action) -> Result<String, Error> {
        match action {
            Action::Record(name) => {
                self._recording.record(recording::Request {
                    context: &mut self._backend.context,
                    device: name.as_deref(),
                })?;
                Ok("Recording microphone, t stops".into())
            }
            Action::Stop => {
                self._recording.poll()?;
                self._recording.stop();
                Ok("Microphone test stopped, Space replays".into())
            }
            Action::Play => {
                self._recording.play(&mut self._backend.context)?;
                Ok("Playing microphone test".into())
            }
            Action::Discard => {
                self._recording.clear();
                Ok("Microphone test discarded".into())
            }
            Action::Refresh => Ok("Refreshed".into()),
            _ => unreachable!(),
        }
    }

    // moving streams is best effort, every failure is reported at the end
    fn _default(
        &mut self,
        change: DefaultChange,
    ) -> Result<String, Error> {
        let DefaultChange {
            target,
            move_streams,
        } = change;
        let device =
            self._snapshot.device(target).context(DeviceGoneSnafu)?;
        let name = device.name.clone();
        self.command(|context, cb| match target {
            Target::Output(_) => context.set_default_sink(&name, cb),
            _ => context.set_default_source(&name, cb),
        })?;
        if !move_streams {
            return Ok(
                "Default changed, existing streams kept".into()
            );
        }
        let streams: Vec<Target> = self
            ._snapshot
            .applications
            .iter()
            .filter(|app| {
                app.controls.target.is_output() == target.is_output()
                    && app.device != target.id()
            })
            .map(|app| app.controls.target)
            .collect();
        let failures = streams
            .iter()
            .filter_map(|&stream| {
                let route = Route {
                    stream,
                    device: target.id(),
                };
                let error = self._move(route).err()?;
                Some(format!(
                    "{stream}: {}",
                    ::tui::error_chain(&error)
                ))
            })
            .collect::<Vec<_>>();
        let failures = failures.join(", ");
        ensure!(failures.is_empty(), MoveFailedSnafu { failures });
        Ok("Default changed, existing streams moved".into())
    }

    fn _move(&mut self, route: Route) -> Result<(), Error> {
        let Route { stream, device } = route;
        ensure!(!stream.is_device(), NotStreamSnafu);
        ensure!(
            self._snapshot.controls(stream).is_some(),
            StreamGoneSnafu
        );
        ensure!(
            self._snapshot.devices(stream).iter().any(|item| item
                .controls
                .target
                .id()
                == device),
            DestinationGoneSnafu
        );
        self.command(|context, cb| match stream {
            Target::Playback(id) => context
                .introspect()
                .move_sink_input_by_index(id, device, Some(cb)),
            Target::Capture(id) => context
                .introspect()
                .move_source_output_by_index(id, device, Some(cb)),
            _ => unreachable!(),
        })
    }

    fn _port(&mut self, change: PortChange<'_>) -> Result<(), Error> {
        let PortChange { target, name } = change;
        ensure!(target.is_device(), NotDeviceSnafu);
        ensure!(!name.contains('\0'), PortNameSnafu);
        self.command(|context, cb| match target {
            Target::Output(id) => context
                .introspect()
                .set_sink_port_by_index(id, name, Some(cb)),
            Target::Input(id) => context
                .introspect()
                .set_source_port_by_index(id, name, Some(cb)),
            _ => unreachable!(),
        })
    }

    fn _profile(
        &mut self,
        change: ProfileChange<'_>,
    ) -> Result<(), Error> {
        let ProfileChange { card, name } = change;
        self.command(|context, cb| {
            context.introspect().set_card_profile_by_index(
                card,
                name,
                Some(cb),
            )
        })
    }
}
