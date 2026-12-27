use ratatui_image::FontSize;
use snafu::{OptionExt, ResultExt, Snafu, ensure};
use std::{
    env, io, num::ParseIntError, process::Command,
    string::FromUtf8Error,
};

pub(super) struct Pane {
    _id: String,
    _previous: Option<String>,
}

pub(super) struct Attachment {
    pub pane: Pane,
    pub cell: FontSize,
    pub terminal: String,
}

#[derive(Debug, Snafu)]
pub(super) enum Error {
    #[snafu(display("tmux pane is unknown"))]
    Unknown { source: env::VarError },

    #[snafu(display("can't run tmux"))]
    Spawn { source: io::Error },

    #[snafu(display("tmux failed: {stderr}"))]
    Failed { stderr: String },

    #[snafu(display("tmux printed non-UTF-8 output"))]
    Encoding { source: FromUtf8Error },

    #[snafu(display("tmux didn't report {field}"))]
    Missing { field: &'static str },

    #[snafu(display("tmux reported an invalid {field}"))]
    Number {
        field: &'static str,
        source: ParseIntError,
    },

    #[snafu(display("tmux reported zero-sized cells"))]
    EmptyCell,

    #[snafu(display("unknown tmux passthrough setting {value}"))]
    Passthrough { value: String },
}

const OPTION: &str = "allow-passthrough";

const FORMAT: &str = concat!(
    "#{allow-passthrough} #{client_termname} ",
    "#{client_cell_width} #{client_cell_height}",
);

impl Pane {
    pub(super) fn open() -> Result<Attachment, Error> {
        let id = env::var("TMUX_PANE").context(UnknownSnafu)?;
        let info = _read(
            _command("display-message", &id).args(["-p", FORMAT]),
        )?;
        let mut fields = info.split_whitespace();
        let passthrough = _field(fields.next(), "passthrough")?;
        let terminal = _field(fields.next(), "client terminal")?;
        let width = _number(fields.next(), "cell width")?;
        let height = _number(fields.next(), "cell height")?;
        ensure!(width != 0 && height != 0, EmptyCellSnafu);
        let mut pane = Self {
            _id: id,
            _previous: None,
        };
        pane._allow(passthrough)?;
        Ok(Attachment {
            pane,
            cell: FontSize::new(width, height),
            terminal: terminal.to_owned(),
        })
    }

    fn _allow(&mut self, passthrough: &str) -> Result<(), Error> {
        match passthrough {
            "on" | "all" => Ok(()),
            "off" => {
                let previous = self._local_setting()?;
                _output(
                    _command("set-option", &self._id)
                        .args(["-p", OPTION, "on"]),
                )?;
                self._previous = Some(previous);
                Ok(())
            }
            value => PassthroughSnafu { value }.fail(),
        }
    }

    fn _local_setting(&self) -> Result<String, Error> {
        _read(
            _command("show-options", &self._id)
                .args(["-pqv", OPTION]),
        )
    }

    fn _restore(&self, previous: &str) -> Result<(), Error> {
        if self._local_setting()? != "on" {
            return Ok(());
        }
        let mut command = _command("set-option", &self._id);
        if previous.is_empty() {
            command.args(["-pu", OPTION]);
        } else {
            command.args(["-p", OPTION, previous]);
        }
        _output(&mut command)?;
        Ok(())
    }
}

impl Drop for Pane {
    fn drop(&mut self) {
        // drop has no caller to report to, and a pane left with
        // passthrough on is harmless
        if let Some(previous) = &self._previous {
            let _restored = self._restore(previous);
        }
    }
}

fn _command(action: &str, pane: &str) -> Command {
    let mut command = Command::new("tmux");
    command.args([action, "-t", pane]);
    command
}

fn _read(command: &mut Command) -> Result<String, Error> {
    let output = String::from_utf8(_output(command)?)
        .context(EncodingSnafu)?;
    Ok(output.trim().to_owned())
}

fn _output(command: &mut Command) -> Result<Vec<u8>, Error> {
    let output = command.output().context(SpawnSnafu)?;
    ensure!(
        output.status.success(),
        FailedSnafu {
            stderr: String::from_utf8_lossy(&output.stderr).trim()
        }
    );
    Ok(output.stdout)
}

fn _field<'a>(
    value: Option<&'a str>,
    field: &'static str,
) -> Result<&'a str, Error> {
    value.context(MissingSnafu { field })
}

fn _number(
    value: Option<&str>,
    field: &'static str,
) -> Result<u16, Error> {
    _field(value, field)?.parse().context(NumberSnafu { field })
}
