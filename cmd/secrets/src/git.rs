use snafu::{OptionExt, ResultExt, Snafu, ensure};
use std::{
    ffi::OsStr,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, ExitStatus, Output, Stdio},
    string::FromUtf8Error,
    thread,
};
use tempfile::TempDir;

pub struct Git {
    _root: PathBuf,
    _index: Option<PathBuf>,
}

pub struct Feed<'a> {
    pub args: &'a [&'a str],
    pub bytes: &'a [u8],
}

// an index of its own, so what somebody staged is never used or touched
pub struct Scratch {
    pub git: Git,
    _directory: TempDir,
}

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(display("can't start git {command}"))]
    Start { command: String, source: io::Error },

    #[snafu(display("git {command} isn't piped"))]
    Pipe { command: String },

    #[snafu(display("can't wait for git {command}"))]
    Wait { command: String, source: io::Error },

    #[snafu(display("can't pass data to git {command}"))]
    Feed { command: String, source: io::Error },

    #[snafu(display("git {command} input thread panicked"))]
    Panicked { command: String },

    #[snafu(display("git {command} failed ({status}): {stderr}"))]
    Failed {
        command: String,
        status: ExitStatus,
        stderr: String,
    },

    #[snafu(display(
        "git {command} printed something that isn't text"
    ))]
    Encoding {
        command: String,
        source: FromUtf8Error,
    },

    #[snafu(display("can't make a temporary folder"))]
    Temporary { source: io::Error },
}

const OPTIONS: [&str; 10] = [
    "--git-dir=.git",
    "--work-tree=.",
    "-c",
    "core.hooksPath=/dev/null",
    "-c",
    "core.fsmonitor=false",
    "-c",
    "core.fsync=all",
    "-c",
    "core.sparseCheckout=false",
];

const INHERITED: [&str; 7] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_NAMESPACE",
];

impl Git {
    pub fn new(root: &Path) -> Self {
        Self {
            _root: root.into(),
            _index: None,
        }
    }

    pub fn init(root: &Path) -> Result<(), Error> {
        if root.join(".git").is_dir() {
            return Ok(());
        }
        let output = Command::new("git")
            .current_dir(root)
            .env("LC_ALL", "C")
            .args(["init", "--quiet"])
            .output()
            .context(StartSnafu { command: "init" })?;
        _succeeded(&["init"], &output)
    }

    pub fn root(&self) -> &Path {
        &self._root
    }

    pub fn scratch(&self) -> Result<Scratch, Error> {
        let directory =
            tempfile::tempdir().context(TemporarySnafu)?;
        Ok(Scratch {
            git: Self {
                _root: self._root.clone(),
                _index: Some(directory.path().join("index")),
            },
            _directory: directory,
        })
    }

    pub fn bytes(&self, args: &[&str]) -> Result<Vec<u8>, Error> {
        let output = self._output(args)?;
        _succeeded(args, &output)?;
        Ok(output.stdout)
    }

    pub fn text(&self, args: &[&str]) -> Result<String, Error> {
        _text(args, self.bytes(args)?)
    }

    // git answers 1 when what it looked for isn't there
    pub fn find(
        &self,
        args: &[&str],
    ) -> Result<Option<String>, Error> {
        let output = self._output(args)?;
        if output.status.code() == Some(1) {
            return Ok(None);
        }
        _succeeded(args, &output)?;
        _text(args, output.stdout).map(Some)
    }

    pub fn feed(&self, feed: &Feed<'_>) -> Result<String, Error> {
        let Feed { args, bytes } = *feed;
        let command = || _name(args);
        let mut child = self
            ._command(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context(StartSnafu { command: command() })?;
        let mut stdin = child
            .stdin
            .take()
            .context(PipeSnafu { command: command() })?;
        let (output, written) = thread::scope(|scope| {
            let writer = scope.spawn(move || stdin.write_all(bytes));
            (child.wait_with_output(), writer.join())
        });
        let output =
            output.context(WaitSnafu { command: command() })?;
        _succeeded(args, &output)?;
        written
            .map_err(|_| {
                PanickedSnafu { command: command() }.build()
            })?
            .context(FeedSnafu { command: command() })?;
        _text(args, output.stdout)
    }

    // keeps the terminal, so git can ask for a password
    pub fn push(&self, args: &[&str]) -> Result<(), Error> {
        let output =
            self._plain(args).output().context(StartSnafu {
                command: _name(args),
            })?;
        _succeeded(args, &output)
    }

    fn _output(&self, args: &[&str]) -> Result<Output, Error> {
        self._command(args).output().context(StartSnafu {
            command: _name(args),
        })
    }

    fn _command(&self, args: &[&str]) -> Command {
        let mut command = self._plain(args);
        command.stdin(Stdio::null());
        command
    }

    fn _plain(&self, args: &[&str]) -> Command {
        let mut command = Command::new("git");
        for variable in INHERITED {
            command.env_remove(variable);
        }
        if let Some(index) = &self._index {
            command.env("GIT_INDEX_FILE", index);
        }
        command
            .current_dir(&self._root)
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            .env("LC_ALL", "C")
            .args(OPTIONS)
            .args(args.iter().map(OsStr::new));
        command
    }
}

fn _succeeded(args: &[&str], output: &Output) -> Result<(), Error> {
    ensure!(
        output.status.success(),
        FailedSnafu {
            command: _name(args),
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).trim(),
        }
    );
    Ok(())
}

fn _text(args: &[&str], bytes: Vec<u8>) -> Result<String, Error> {
    let text = String::from_utf8(bytes).context(EncodingSnafu {
        command: _name(args),
    })?;
    Ok(text.trim_end_matches('\n').to_owned())
}

fn _name(args: &[&str]) -> String {
    args.first().copied().unwrap_or_default().to_owned()
}
