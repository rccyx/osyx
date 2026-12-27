use super::{
    command::{self, Invocation},
    error::{CountSnafu, CountsSnafu, Error, MissingSnafu, RttSnafu},
};
use crate::model::Latency;
use snafu::{OptionExt, ResultExt, ensure};
use std::{collections::VecDeque, net::IpAddr, time::Duration};

pub(super) struct Target<'a> {
    pub interface: &'a str,
    pub ip: IpAddr,
    pub quick: bool,
}

#[derive(Default)]
pub(super) struct History {
    _gateway: Option<IpAddr>,
    _samples: VecDeque<Latency>,
}

#[derive(Clone, Copy)]
pub(super) struct Observation {
    pub gateway: IpAddr,
    pub last: Latency,
}

const WINDOW: usize = 8;
const QUICK: [&str; 6] = ["-c", "1", "-W", "0.7", "-w", "1"];
const FULL: [&str; 8] =
    ["-c", "3", "-i", "0.25", "-W", "1", "-w", "2"];
const LIMIT: Duration = Duration::from_secs(3);
// ping exits 1 when the gateway didn't answer, which is a reading too
const NO_REPLY: i32 = 1;

impl History {
    pub fn record(&mut self, observation: Observation) -> Latency {
        let Observation { gateway, last } = observation;
        if self._gateway != Some(gateway) {
            self._samples.clear();
            self._gateway = Some(gateway);
        }
        self._samples.push_back(last);
        if self._samples.len() > WINDOW {
            self._samples.pop_front();
        }
        Latency {
            rtt_ms: last.rtt_ms,
            sent: self
                ._samples
                .iter()
                .map(|sample| sample.sent)
                .sum(),
            received: self
                ._samples
                .iter()
                .map(|sample| sample.received)
                .sum(),
        }
    }
}

pub(super) async fn probe(
    target: Target<'_>,
) -> Result<Latency, Error> {
    let ip = target.ip.to_string();
    let timing: &[&str] = if target.quick { &QUICK } else { &FULL };
    let mut args = vec!["-n", "-q", "-I", target.interface];
    args.extend_from_slice(timing);
    args.push(&ip);
    let output = command::output(Invocation {
        program: "ping",
        args: &args,
        limit: LIMIT,
    })
    .await?;
    if !matches!(output.status.code(), Some(0 | NO_REPLY)) {
        return Err(command::exited("ping", &output));
    }
    _summary(command::text(&output.stdout, "ping output")?)
}

fn _summary(text: &str) -> Result<Latency, Error> {
    let summary = text
        .lines()
        .find(|line| line.contains(" packets transmitted, "))
        .context(MissingSnafu {
            what: "ping packet counts",
        })?;
    let mut fields = summary.split(", ");
    let sent = _count(fields.next())?;
    let received = _count(fields.next())?;
    ensure!(
        sent > 0 && received <= sent,
        CountsSnafu { sent, received }
    );
    let rtt_ms = if received == 0 {
        None
    } else {
        Some(_rtt(text)?)
    };
    Ok(Latency {
        rtt_ms,
        sent,
        received,
    })
}

fn _rtt(text: &str) -> Result<f64, Error> {
    let average = text
        .lines()
        .find_map(|line| {
            let (key, values) = line.split_once(" = ")?;
            key.starts_with("rtt ").then_some(values)
        })
        .and_then(|values| values.split('/').nth(1))
        .context(MissingSnafu {
            what: "ping round trip time",
        })?;
    average.parse().context(RttSnafu)
}

fn _count(field: Option<&str>) -> Result<u16, Error> {
    let what = "ping packet count";
    field
        .and_then(|field| field.split_whitespace().next())
        .context(MissingSnafu { what })?
        .parse()
        .context(CountSnafu { what })
}
