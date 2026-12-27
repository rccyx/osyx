use super::{
    error::{DeviceSnafu, Error},
    picker,
};
use crate::cli::Args;
use audio::capture::{self, DeviceKind, Options};
use snafu::ResultExt;
use std::{env, process::Command};

const MIC: &str = "OSYX_RECORD_MIC";
const DESKTOP: &str = "OSYX_RECORD_DESKTOP";

// none means the user cancelled a picker
pub(super) fn select(args: Args) -> Result<Option<Options>, Error> {
    let mut options = Options::default();
    if args.desktop {
        let Some(name) = _choose(DeviceKind::Desktop)? else {
            return Ok(None);
        };
        options.desktop = Some(name);
    }
    if args.mic {
        let Some(name) = _choose(DeviceKind::Microphone)? else {
            return Ok(None);
        };
        options.mic = Some(name);
    }
    Ok(Some(options))
}

pub(super) fn forward(command: &mut Command, options: &Options) {
    command.env_remove(MIC).env_remove(DESKTOP);
    if let Some(name) = &options.mic {
        command.env(MIC, name);
    }
    if let Some(name) = &options.desktop {
        command.env(DESKTOP, name);
    }
}

pub(super) fn options(args: Args) -> Result<Option<Options>, Error> {
    if !args.mic && !args.desktop {
        return Ok(None);
    }
    Ok(Some(Options {
        mic: _chosen(args.mic, MIC)?,
        desktop: _chosen(args.desktop, DESKTOP)?,
    }))
}

fn _choose(kind: DeviceKind) -> Result<Option<String>, Error> {
    let title = match kind {
        DeviceKind::Desktop => "Select desktop output",
        DeviceKind::Microphone => "Select microphone",
    };
    let devices = capture::devices(kind)?;
    picker::choose(title, &devices)
}

fn _chosen(
    enabled: bool,
    key: &'static str,
) -> Result<Option<String>, Error> {
    if !enabled {
        return Ok(None);
    }
    env::var(key).map(Some).context(DeviceSnafu { key })
}
