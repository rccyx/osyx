use crate::{Identity, Process, Snapshot};
use error::{
    ListSnafu, ParseSnafu, ReadSnafu, ReplacedSnafu, VanishedSnafu,
};
use parse::{Clock, Cpu, Memory};
use snafu::{ResultExt, ensure};
use std::{
    collections::HashMap,
    fs::{self, DirEntry},
    io,
    path::{Path, PathBuf},
};

pub use error::Error;
pub use signals::signal;

mod error;
mod inspect;
mod parse;
mod signals;
#[cfg(test)]
#[path = "../../tests/unit/linux.rs"]
mod tests;

pub struct Monitor {
    _root: PathBuf,
    _previous: Option<Cpu>,
    _ticks: HashMap<Identity, u64>,
    _io: Option<inspect::IoSample>,
    _hz: u64,
    _page_size: u64,
}

struct Text {
    path: PathBuf,
    text: String,
}

enum Visit {
    Skip,
    Hidden,
    Found(Process),
}

const PAGE_SIZE: u64 = 4096;

impl Monitor {
    #[must_use]
    pub fn new() -> Self {
        Self::_at(PathBuf::from("/proc"))
    }

    fn _at(root: PathBuf) -> Self {
        Self {
            _root: root,
            _previous: None,
            _ticks: HashMap::new(),
            _io: None,
            _hz: rustix::param::clock_ticks_per_second(),
            _page_size: u64::try_from(rustix::param::page_size())
                .unwrap_or(PAGE_SIZE),
        }
    }

    /// Reads system totals and every visible process from `/proc`.
    ///
    /// # Errors
    ///
    /// Fails when `/proc` can't be listed, or when its `stat`,
    /// `meminfo` or `uptime` files can't be read or parsed.
    pub fn sample(&mut self) -> Result<Snapshot, Error> {
        let cpu = self._read("stat")?.parse(parse::cpu)?;
        let Memory { total, available } =
            self._read("meminfo")?.parse(parse::memory)?;
        let clock = Clock {
            hz: self._hz,
            page_size: self._page_size,
            uptime: self._read("uptime")?.parse(parse::uptime)?,
        };
        let elapsed = self._previous.and_then(|previous| {
            cpu.total.checked_sub(previous.total)
        });
        let usage = self._previous.zip(elapsed).and_then(
            |(previous, elapsed)| {
                let idle = cpu.idle.checked_sub(previous.idle)?;
                parse::ratio(elapsed.saturating_sub(idle), elapsed)
            },
        );
        let visits: Vec<_> = fs::read_dir(&self._root)
            .context(ListSnafu { path: &self._root })?
            .map(|entry| _visit(entry, &clock))
            .collect();
        let inaccessible = visits
            .iter()
            .filter(|visit| matches!(visit, Visit::Hidden))
            .count();
        let ticks = &self._ticks;
        let share = |process: &Process| {
            let spent = process
                .ticks
                .checked_sub(*ticks.get(&process.id)?)?;
            parse::ratio(spent, elapsed?)
        };
        let processes: Vec<_> = visits
            .into_iter()
            .filter_map(Visit::found)
            .map(|mut process| {
                process.cpu = share(&process);
                process
            })
            .collect();
        self._previous = Some(cpu);
        self._ticks = processes
            .iter()
            .map(|process| (process.id, process.ticks))
            .collect();
        Ok(Snapshot {
            processes,
            cpu: usage,
            memory_total: total,
            memory_available: available,
            inaccessible,
        })
    }

    fn _read(&self, name: &str) -> Result<Text, Error> {
        let path = self._root.join(name);
        let text = fs::read_to_string(&path)
            .context(ReadSnafu { path: &path })?;
        Ok(Text { path, text })
    }
}

impl Default for Monitor {
    fn default() -> Self {
        Self::new()
    }
}

impl Text {
    fn parse<T>(
        &self,
        parse: fn(&str) -> Result<T, Error>,
    ) -> Result<T, Error> {
        parse(&self.text).context(ParseSnafu { path: &self.path })
    }
}

impl Visit {
    fn found(self) -> Option<Process> {
        match self {
            Self::Found(process) => Some(process),
            Self::Skip | Self::Hidden => None,
        }
    }
}

// an unreadable entry counts as hidden, a non-numeric one isn't a
// process at all
fn _visit(entry: io::Result<DirEntry>, clock: &Clock) -> Visit {
    let Ok(entry) = entry else {
        return Visit::Hidden;
    };
    let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>()
    else {
        return Visit::Skip;
    };
    match _read_process(&entry.path(), clock) {
        Some(process) if process.id.pid == pid => {
            Visit::Found(process)
        }
        Some(_) => Visit::Skip,
        None => Visit::Hidden,
    }
}

fn _read_process(path: &Path, clock: &Clock) -> Option<Process> {
    let mut process = parse::stat(
        &String::from_utf8_lossy(&fs::read(path.join("stat")).ok()?),
        clock,
    )
    .ok()?;
    if let Ok(status) = fs::read(path.join("status")) {
        process.uid =
            parse::field(&String::from_utf8_lossy(&status), "Uid");
    }
    // a PID can disappear or be reused between the two reads
    let current = parse::identity(&String::from_utf8_lossy(
        &fs::read(path.join("stat")).ok()?,
    ))
    .ok()?;
    (current == process.id).then_some(process)
}

fn _verify(path: &Path, id: Identity) -> Result<(), Error> {
    let pid = id.pid;
    let stat =
        fs::read(path.join("stat")).context(VanishedSnafu { pid })?;
    let current = parse::identity(&String::from_utf8_lossy(&stat))?;
    ensure!(current == id, ReplacedSnafu { pid });
    Ok(())
}
