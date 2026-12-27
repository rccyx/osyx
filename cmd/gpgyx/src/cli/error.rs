use crate::{browser, config, files, gpg};
use snafu::Snafu;
use std::{fmt::Write, io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Gpg { source: gpg::Error },

    #[snafu(transparent)]
    Files { source: files::Error },

    #[snafu(transparent)]
    Config { source: config::Error },

    #[snafu(transparent)]
    Browser { source: browser::Error },

    #[snafu(display("credential options require a command"))]
    Credentials,

    #[snafu(display("can't watch for interrupt signals"))]
    Signals { source: io::Error },

    #[snafu(display("no default key configured"))]
    Unconfigured,

    #[snafu(display("--stdout requires exactly one input"))]
    Stdout,

    #[snafu(display(
        "review the listed replacements and rerun with --yes"
    ))]
    Unapproved,

    #[snafu(display("changing the default key requires --yes"))]
    Confirm,

    #[snafu(display("can't write output"))]
    Print { source: io::Error },

    #[snafu(display("{}", _failures(failures)))]
    Batch { failures: Vec<Failure> },
}

// one input failing doesn't stop the rest, so each keeps its own cause
#[derive(Debug)]
pub struct Failure {
    pub path: PathBuf,
    pub source: files::Error,
}

fn _failures(failures: &[Failure]) -> String {
    let mut text = String::new();
    for failure in failures {
        let chain =
            tui::escape_control(&tui::error_chain(&failure.source));
        let path =
            tui::escape_control(&failure.path.to_string_lossy());
        let _written = writeln!(text, "{path}: {chain}");
    }
    text.trim_end().to_owned()
}
