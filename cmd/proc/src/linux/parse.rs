use super::error::{
    CounterSnafu, Error, FieldSnafu, IncompleteSnafu, InvalidSnafu,
    MissingSnafu, RangeSnafu, ZeroSnafu,
};
use crate::{Identity, Process};
use snafu::{OptionExt, ResultExt, ensure};
use std::str::FromStr;

#[derive(Clone, Copy, Debug)]
pub(super) struct Cpu {
    pub total: u64,
    pub idle: u64,
}

pub(super) struct Memory {
    pub total: u64,
    pub available: u64,
}

pub(super) struct Clock {
    pub hz: u64,
    pub page_size: u64,
    pub uptime: u64,
}

// field positions after the closing parenthesis of the name in
// /proc/<pid>/stat, counted from the state field
const PARENT: usize = 1;
const USER_TICKS: usize = 11;
const SYSTEM_TICKS: usize = 12;
const THREADS: usize = 17;
const START: usize = 19;
const RSS: usize = 21;

pub(super) fn cpu(text: &str) -> Result<Cpu, Error> {
    let mut fields = text
        .lines()
        .next()
        .context(MissingSnafu {
            field: "CPU counters",
        })?
        .split_whitespace();
    ensure!(
        fields.next() == Some("cpu"),
        MissingSnafu {
            field: "aggregate CPU counters"
        }
    );
    // guest time is already counted in user time, so only the first
    // eight counters make up the total
    let counters = fields
        .take(8)
        .map(str::parse::<u64>)
        .collect::<Result<Vec<_>, _>>()
        .context(InvalidSnafu {
            field: "CPU counter",
        })?;
    ensure!(
        counters.len() >= 4,
        IncompleteSnafu {
            field: "CPU counters"
        }
    );
    let total =
        counters.iter().copied().fold(0_u64, u64::saturating_add);
    let idle = counters
        .iter()
        .skip(3)
        .take(2)
        .copied()
        .fold(0_u64, u64::saturating_add);
    Ok(Cpu { total, idle })
}

pub(super) fn ratio(part: u64, total: u64) -> Option<u64> {
    let value = u128::from(part)
        .saturating_mul(10_000)
        .checked_div(u128::from(total))?;
    u64::try_from(value.min(10_000)).ok()
}

pub(super) fn field<T: FromStr>(text: &str, name: &str) -> Option<T> {
    text.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        (key == name)
            .then(|| value.split_whitespace().next()?.parse().ok())
            .flatten()
    })
}

pub(super) fn kib(text: &str, name: &str) -> Option<u64> {
    field::<u64>(text, name).map(|value| value.saturating_mul(1024))
}

pub(super) fn memory(text: &str) -> Result<Memory, Error> {
    let total = kib(text, "MemTotal")
        .context(MissingSnafu { field: "MemTotal" })?;
    let available =
        kib(text, "MemAvailable").context(MissingSnafu {
            field: "MemAvailable",
        })?;
    ensure!(total > 0, ZeroSnafu { field: "MemTotal" });
    Ok(Memory {
        total,
        available: available.min(total),
    })
}

pub(super) fn uptime(text: &str) -> Result<u64, Error> {
    let seconds = text
        .split_whitespace()
        .next()
        .and_then(|uptime| uptime.split('.').next())
        .context(MissingSnafu { field: "uptime" })?;
    seconds.parse().context(InvalidSnafu { field: "uptime" })
}

pub(super) fn stat(
    text: &str,
    clock: &Clock,
) -> Result<Process, Error> {
    let (pid, tail) =
        text.split_once(" (").context(MissingSnafu {
            field: "process name",
        })?;
    let (name, fields) =
        tail.rsplit_once(") ").context(IncompleteSnafu {
            field: "process name",
        })?;
    let fields: Vec<_> = fields.split_whitespace().collect();
    let number = |index: usize| -> Result<u64, Error> {
        fields
            .get(index)
            .context(FieldSnafu { index })?
            .parse()
            .context(CounterSnafu { index })
    };
    let start_ticks = number(START)?;
    let rss = fields
        .get(RSS)
        .and_then(|value| value.parse::<i64>().ok())
        .and_then(|value| u64::try_from(value).ok())
        .map(|pages| pages.saturating_mul(clock.page_size));
    let seconds =
        start_ticks.checked_div(clock.hz).context(ZeroSnafu {
            field: "clock tick rate",
        })?;
    Ok(Process {
        id: Identity {
            pid: pid
                .parse()
                .context(InvalidSnafu { field: "PID" })?,
            start_ticks,
        },
        name: name.to_owned(),
        parent: u32::try_from(number(PARENT)?).context(
            RangeSnafu {
                field: "parent PID",
            },
        )?,
        uid: None,
        state: fields
            .first()
            .and_then(|value| value.chars().next())
            .context(MissingSnafu {
                field: "process state",
            })?,
        cpu: None,
        rss,
        threads: u32::try_from(number(THREADS)?).context(
            RangeSnafu {
                field: "thread count",
            },
        )?,
        age: clock.uptime.saturating_sub(seconds),
        ticks: number(USER_TICKS)?
            .saturating_add(number(SYSTEM_TICKS)?),
    })
}

pub(super) fn identity(text: &str) -> Result<Identity, Error> {
    let (pid, tail) =
        text.split_once(" (").context(MissingSnafu {
            field: "process name",
        })?;
    let (_, fields) =
        tail.rsplit_once(") ").context(IncompleteSnafu {
            field: "process name",
        })?;
    let start_ticks = fields
        .split_whitespace()
        .nth(START)
        .context(MissingSnafu {
            field: "start time",
        })?
        .parse()
        .context(InvalidSnafu {
            field: "start time",
        })?;
    Ok(Identity {
        pid: pid.parse().context(InvalidSnafu { field: "PID" })?,
        start_ticks,
    })
}
