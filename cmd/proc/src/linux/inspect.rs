use super::{_verify, Error, Monitor, parse};
use crate::{Details, Identity};
use std::{fs, path::Path, time::Instant};

pub(super) struct IoSample {
    id: Identity,
    at: Instant,
    read: Option<u64>,
    written: Option<u64>,
}

#[derive(Default)]
struct Rates {
    read: Option<u64>,
    write: Option<u64>,
}

impl Monitor {
    /// Reads the details of one process, checking before and after
    /// that the PID still belongs to the same process.
    ///
    /// # Errors
    ///
    /// Fails when the process is gone or was replaced by another.
    pub fn inspect(
        &mut self,
        id: Identity,
    ) -> Result<Details, Error> {
        let path = self._root.join(id.pid.to_string());
        _verify(&path, id)?;
        let status = _text(&path.join("status"));
        let smaps = _text(&path.join("smaps_rollup"));
        let io = _text(&path.join("io"));
        let sample = IoSample {
            id,
            at: Instant::now(),
            read: io
                .as_deref()
                .and_then(|s| parse::field(s, "read_bytes")),
            written: io
                .as_deref()
                .and_then(|s| parse::field(s, "write_bytes")),
        };
        let previous =
            self._io.as_ref().filter(|previous| previous.id == id);
        let rates = previous
            .map(|previous| sample.rates(previous))
            .unwrap_or_default();
        let details = Details {
            executable: _link(&path.join("exe")),
            directory: _link(&path.join("cwd")),
            command: _command(&path.join("cmdline")),
            user: status
                .as_deref()
                .and_then(|s| parse::field(s, "Uid"))
                .map(_user),
            swap: status
                .as_deref()
                .and_then(|s| parse::kib(s, "VmSwap")),
            pss: smaps.as_deref().and_then(|s| parse::kib(s, "Pss")),
            read: sample.read,
            written: sample.written,
            read_rate: rates.read,
            write_rate: rates.write,
        };
        _verify(&path, id)?;
        self._io = Some(sample);
        Ok(details)
    }
}

impl IoSample {
    fn rates(&self, previous: &Self) -> Rates {
        let Some(elapsed) =
            self.at.checked_duration_since(previous.at)
        else {
            return Rates::default();
        };
        let convert =
            |current: Option<u64>, old: Option<u64>| -> Option<u64> {
                let bytes = u128::from(current?.checked_sub(old?)?);
                u64::try_from(
                    bytes
                        .saturating_mul(1_000_000_000)
                        .checked_div(elapsed.as_nanos())?,
                )
                .ok()
            };
        Rates {
            read: convert(self.read, previous.read),
            write: convert(self.written, previous.written),
        }
    }
}

fn _text(path: &Path) -> Option<String> {
    fs::read(path)
        .ok()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

fn _link(path: &Path) -> Option<String> {
    fs::read_link(path)
        .ok()
        .map(|path| path.to_string_lossy().into_owned())
}

fn _command(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let command = bytes
        .split(|byte| *byte == 0)
        .filter(|arg| !arg.is_empty())
        .map(|arg| String::from_utf8_lossy(arg).into_owned())
        .collect::<Vec<_>>()
        .join(" ");
    (!command.is_empty()).then_some(command)
}

fn _user(uid: u32) -> String {
    _text(Path::new("/etc/passwd"))
        .and_then(|passwd| {
            passwd.lines().find_map(|line| {
                let mut fields = line.split(':');
                let name = fields.next()?;
                let candidate = fields.nth(1)?.parse::<u32>().ok()?;
                (candidate == uid).then(|| name.to_owned())
            })
        })
        .unwrap_or_else(|| uid.to_string())
}
