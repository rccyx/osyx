use super::Link;
use std::{
    error::Error,
    fmt::{self, Display, Formatter},
    sync::Arc,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reading {
    Signals,
    Diagnostics,
    Addresses,
    Route,
    Traffic,
    Probe,
    Station,
    Neighbors,
    Hostnames,
    Discovery,
    Sweep,
    Vendors,
    Models,
    Roster,
}

// the cause is erased because the readings come from the wireless layer,
// and the model sits below it. nothing branches on it, it's only shown
#[derive(Clone, Debug)]
pub struct Warning {
    pub reading: Reading,
    pub source: Arc<dyn Error + Send + Sync>,
}

pub struct Observed<T, E> {
    pub reading: Reading,
    pub result: Result<T, E>,
}

impl Warning {
    pub fn new<E>(reading: Reading, source: E) -> Self
    where
        E: Error + Send + Sync + 'static,
    {
        Self {
            reading,
            source: Arc::new(source),
        }
    }
}

impl Link {
    // a failed reading leaves the rest of the link usable, so it's kept
    // as a warning for the reader instead of failing the snapshot
    pub fn note<T, E>(
        &mut self,
        observed: Observed<T, E>,
    ) -> Option<T>
    where
        E: Error + Send + Sync + 'static,
    {
        let Observed { reading, result } = observed;
        match result {
            Ok(value) => Some(value),
            Err(source) => {
                self.warnings.push(Warning::new(reading, source));
                None
            }
        }
    }
}

impl Reading {
    const fn _noun(self) -> &'static str {
        match self {
            Self::Signals => "scan signal levels",
            Self::Diagnostics => "station diagnostics",
            Self::Addresses => "IP addresses",
            Self::Route => "the default route",
            Self::Traffic => "live traffic",
            Self::Probe => "gateway latency",
            Self::Station => "Wi-Fi station statistics",
            Self::Neighbors => "LAN neighbors",
            Self::Hostnames => "LAN hostnames",
            Self::Discovery => "local service announcements",
            Self::Sweep => "the subnet sweep",
            Self::Vendors => "the hardware maker list",
            Self::Models => "UPnP device descriptions",
            Self::Roster => "the device history",
        }
    }
}

impl Display for Warning {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "can't read {}", self.reading._noun())
    }
}

impl Error for Warning {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&*self.source)
    }
}
