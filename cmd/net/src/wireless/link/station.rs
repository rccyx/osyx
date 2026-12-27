use super::{Error, latency, stats};
use crate::model::{
    Diagnostics, Latency, Link, Observed, Reading, Traffic,
};
use std::time::Duration;
use tokio::time::sleep;

// live readings of the connected radio, reset whenever the network
// changes so a rate never spans two networks
#[derive(Default)]
pub(super) struct Station {
    _network: Option<String>,
    _sample: Option<stats::Sample>,
    _history: latency::History,
}

pub(super) struct StationQuery<'a> {
    pub link: &'a mut Link,
    pub interface: &'a str,
    pub quick: bool,
}

// a quick sample pair still needs some distance to give a rate
const SAMPLE_GAP: Duration = Duration::from_millis(300);

impl Station {
    pub fn follow(&mut self, network: Option<&String>) {
        if self._network.as_ref() != network {
            *self = Self {
                _network: network.cloned(),
                ..Self::default()
            };
        }
    }

    pub async fn observe(&mut self, query: StationQuery<'_>) {
        let StationQuery {
            link,
            interface,
            quick,
        } = query;
        let target =
            link.telemetry.gateway.map(|ip| latency::Target {
                interface,
                ip,
                quick,
            });
        let (traffic, ping, radio) = tokio::join!(
            self._traffic(interface),
            _probe(target),
            _radio(link.diagnostics.as_mut(), interface),
        );
        link.telemetry.traffic = link
            .note(Observed {
                reading: Reading::Traffic,
                result: traffic,
            })
            .flatten();
        link.note(Observed {
            reading: Reading::Station,
            result: radio,
        });
        let Some(ping) = link.note(Observed {
            reading: Reading::Probe,
            result: ping,
        }) else {
            return;
        };
        match (link.telemetry.gateway, ping) {
            (Some(gateway), Some(last)) => {
                link.telemetry.latency =
                    Some(self._history.record(
                        latency::Observation { gateway, last },
                    ));
            }
            _ => self._history = latency::History::default(),
        }
    }

    async fn _traffic(
        &mut self,
        interface: &str,
    ) -> Result<Option<Traffic>, Error> {
        let previous = match self._sample.take() {
            Some(sample) if sample.is_recent() => sample,
            _ => {
                let sample = stats::sample(interface).await?;
                sleep(SAMPLE_GAP).await;
                sample
            }
        };
        let sample = stats::sample(interface).await?;
        let rate = sample.traffic(&previous);
        self._sample = Some(sample);
        Ok(rate)
    }
}

async fn _probe(
    target: Option<latency::Target<'_>>,
) -> Result<Option<Latency>, Error> {
    let Some(target) = target else {
        return Ok(None);
    };
    latency::probe(target).await.map(Some)
}

async fn _radio(
    diagnostics: Option<&mut Diagnostics>,
    interface: &str,
) -> Result<(), Error> {
    let Some(diagnostics) = diagnostics else {
        return Ok(());
    };
    stats::station(diagnostics, interface).await
}
