use crate::{
    error::{
        EditorExitSnafu, EditorLaunchSnafu, EditorScopeSnafu,
        EditorSnafu, FileSnafu, Result, RuleSnafu,
    },
    protection,
    store::{self, Save, Snapshot, Vlt},
};
use rustix::fs::{MemfdFlags, OFlags, fcntl_setfl, memfd_create};
use snafu::{ResultExt, ensure};
use std::{
    fs::File,
    io::{
        self, ErrorKind, PipeReader, PipeWriter, Read, Seek, Write,
    },
    os::{fd::AsRawFd, unix::fs::PermissionsExt},
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
    thread,
    time::Duration,
};
use zeroize::Zeroizing;

struct Edit<'a> {
    vlt: &'a Vlt,
    path: &'a Path,
    previous: Option<Snapshot>,
    baseline: Option<File>,
    candidate: File,
}

const MAX_TEXT: u64 = 32 * 1024 * 1024;
const POLL: Duration = Duration::from_millis(20);

pub struct Request<'a> {
    pub path: &'a Path,
    pub create: bool,
}

pub fn launch(vlt: &Vlt, request: Request<'_>) -> Result<()> {
    if protection::swap_protected()? {
        return open(vlt, request);
    }
    let binary = std::env::current_exe().context(EditorScopeSnafu)?;
    let mut command = Command::new("systemd-run");
    command
        .args([
            "--user",
            "--scope",
            "--quiet",
            "--property=MemorySwapMax=0",
            "--expand-environment=no",
            "--",
        ])
        .arg(binary)
        .arg("edit-buffer");
    if request.create {
        command.arg("--create");
    }
    let output = command
        .arg("--")
        .arg(request.path)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::piped())
        .output()
        .context(EditorScopeSnafu)?;
    ensure!(
        output.status.success(),
        EditorLaunchSnafu {
            details: String::from_utf8_lossy(&output.stderr)
                .trim()
                .to_owned(),
        }
    );
    Ok(())
}

pub fn open(
    vlt: &Vlt,
    Request { path, create }: Request<'_>,
) -> Result<()> {
    let _protection = protection::check()?;
    let workspace = _memory()?;
    let previous = if create {
        vlt.prepare_new(Save {
            path,
            plaintext: &workspace,
            previous: None,
        })?;
        None
    } else {
        let snapshot = vlt.snapshot(path)?;
        let mut output = TextOutput {
            file: &workspace,
            remaining: MAX_TEXT,
        };
        snapshot.read_plaintext(&mut output)?;
        _text(&workspace)?;
        Some(snapshot)
    };
    let baseline = if previous.is_some() {
        Some(_copy(&workspace)?)
    } else {
        None
    };
    let mut edit = Edit {
        vlt,
        path,
        previous,
        baseline,
        candidate: _memory()?,
    };
    edit._run(&workspace)
}

impl Edit<'_> {
    fn _run(&mut self, workspace: &File) -> Result<()> {
        let control = tempfile::Builder::new()
            .prefix("vlt-")
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir_in("/tmp")
            .context(EditorSnafu)?;
        let mut channel = Channel::open()?;
        let mut child = Command::new("nvim")
            .args(["-u", "NONE", "-i", "NONE", "-n", "--cmd"])
            .arg(concat!("lua ", include_str!("setup.lua")))
            .args(["--", _address(workspace).as_str()])
            .env_remove("NVIM")
            .env_remove("VIM")
            .env_remove("VIMRUNTIME")
            .env_remove("NVIM_APPNAME")
            .current_dir(control.path())
            .env("TMPDIR", control.path())
            .env("NVIM_LOG_FILE", "/dev/null")
            .env("VLT_SAVE_REQUEST", _address(&channel.signal))
            .env("VLT_SAVE_REPLY", _address(&channel.inbox))
            .env("VLT_EDIT_CANDIDATE", _address(&self.candidate))
            .spawn()
            .context(EditorSnafu)?;
        let result = self._poll(&mut EditorProcess {
            child: &mut child,
            channel: &mut channel,
        });
        if result.is_err() {
            let _killed = child.kill();
            let _reaped = child.wait();
        }
        result
    }

    fn _poll(
        &mut self,
        process: &mut EditorProcess<'_>,
    ) -> Result<()> {
        while process.child.try_wait().context(EditorSnafu)?.is_none()
        {
            self._step(process.channel)?;
        }
        let status = process.child.wait().context(EditorSnafu)?;
        ensure!(status.success(), EditorExitSnafu { status });
        Ok(())
    }

    fn _step(&mut self, channel: &mut Channel) -> Result<()> {
        let mut signal = [0];
        match channel.requests.read_exact(&mut signal) {
            Ok(()) => self._respond(&mut channel.replies),
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                thread::sleep(POLL);
                Ok(())
            }
            Err(source) => Err(source).context(EditorSnafu),
        }
    }

    fn _respond(&mut self, output: &mut PipeWriter) -> Result<()> {
        let reply = match self._save() {
            Ok(()) => String::new(),
            Err(error) => {
                tui::escape_control(&tui::error_chain(&error))
            }
        };
        let short: String = reply.chars().take(768).collect();
        writeln!(output, "{short}").context(EditorSnafu)
    }

    fn _save(&mut self) -> Result<()> {
        _text(&self.candidate)?;
        if let Some(baseline) = &self.baseline
            && store::contents_equal(baseline, &self.candidate)?
        {
            return Ok(());
        }
        let baseline = _copy(&self.candidate)?;
        let snapshot = self.vlt.publish(Save {
            path: self.path,
            plaintext: &baseline,
            previous: self.previous.as_ref(),
        })?;
        self.baseline = Some(baseline);
        self.previous = Some(snapshot);
        Ok(())
    }
}

struct EditorProcess<'a> {
    child: &'a mut process::Child,
    channel: &'a mut Channel,
}

struct Channel {
    requests: PipeReader,
    signal: PipeWriter,
    inbox: PipeReader,
    replies: PipeWriter,
}

impl Channel {
    fn open() -> Result<Self> {
        let (requests, signal) = io::pipe().context(EditorSnafu)?;
        let (inbox, replies) = io::pipe().context(EditorSnafu)?;
        fcntl_setfl(&requests, OFlags::NONBLOCK)
            .map_err(io::Error::from)
            .context(EditorSnafu)?;
        Ok(Self {
            requests,
            signal,
            inbox,
            replies,
        })
    }
}

fn _memory() -> Result<File> {
    memfd_create("vlt-edit", MemfdFlags::CLOEXEC)
        .map(File::from)
        .map_err(io::Error::from)
        .context(FileSnafu {
            operation: "allocate anonymous edit memory",
            path: PathBuf::from("/proc/self/fd"),
        })
}

fn _address(file: &impl AsRawFd) -> String {
    format!("/proc/{}/fd/{}", process::id(), file.as_raw_fd())
}

fn _copy(mut source: &File) -> Result<File> {
    let mut target = _memory()?;
    source.rewind().context(EditorSnafu)?;
    io::copy(&mut source, &mut target).context(EditorSnafu)?;
    Ok(target)
}

fn _text(mut file: &File) -> Result<()> {
    let bytes = file.metadata().context(EditorSnafu)?.len();
    ensure!(
        bytes <= MAX_TEXT,
        RuleSnafu {
            message: "text exceeds the 32 MiB editor limit"
        }
    );
    let capacity = usize::try_from(bytes)
        .map_err(io::Error::other)
        .context(EditorSnafu)?;
    let mut text = Zeroizing::new(Vec::with_capacity(capacity));
    file.rewind().context(EditorSnafu)?;
    file.take(bytes)
        .read_to_end(&mut text)
        .context(EditorSnafu)?;
    ensure!(
        !text.contains(&0) && std::str::from_utf8(&text).is_ok(),
        RuleSnafu {
            message: "this file isn't UTF-8 text. Use Export to open it locally"
        }
    );
    Ok(())
}

struct TextOutput<'a> {
    file: &'a File,
    remaining: u64,
}

impl Write for TextOutput<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let limit =
            u64::try_from(bytes.len()).map_err(io::Error::other)?;
        if limit > self.remaining {
            return Err(io::Error::other(
                "text exceeds the 32 MiB editor limit",
            ));
        }
        let written = self.file.write(bytes)?;
        let written_size =
            u64::try_from(written).map_err(io::Error::other)?;
        self.remaining = self.remaining.saturating_sub(written_size);
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}
