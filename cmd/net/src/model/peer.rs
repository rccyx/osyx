use std::net::IpAddr;

#[derive(Clone, Debug)]
pub struct Peer {
    pub mac: String,
    pub hostname: Option<String>,
    pub gateway: bool,
    pub neighbors: Vec<Neighbor>,
    pub identity: Identity,
    pub new: bool,
}

#[derive(Clone, Debug)]
pub struct Advertisement {
    pub hostname: String,
    pub addresses: Vec<IpAddr>,
    pub identity: Identity,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct Neighbor {
    #[serde(rename = "dst")]
    pub ip: IpAddr,
    #[serde(default)]
    pub state: Vec<String>,
    #[serde(rename = "confirmed")]
    pub confirmed_secs: Option<u32>,
}

// services are the raw hints the kind was guessed from, mDNS service
// types and UPnP device types. a private address is randomized, phones
// pick one per network, so it carries no maker
#[derive(Clone, Debug, Default)]
pub struct Identity {
    pub maker: Maker,
    pub private: bool,
    pub model: Option<String>,
    pub kind: Kind,
    pub services: Vec<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum Maker {
    Named(String),
    // the maker list is installed but doesn't have this prefix
    Unlisted,
    // no maker list is installed
    #[default]
    Unknown,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Kind {
    Phone,
    Tablet,
    Computer,
    Tv,
    Speaker,
    Printer,
    Router,
    #[default]
    Unknown,
}

#[derive(Clone, Copy, Debug)]
pub struct Census {
    pub isolation: Option<Isolation>,
    pub registry: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Isolation {
    // the access point answers for every address with its own hardware
    // address, so clients never see each other
    Proxied,
    // only the gateway answered a full sweep, which is either an empty
    // network or one that drops traffic between clients
    Silent,
}

impl Peer {
    pub fn new(mac: String, neighbors: Vec<Neighbor>) -> Self {
        Self {
            mac,
            hostname: None,
            gateway: false,
            neighbors,
            identity: Identity::default(),
            new: false,
        }
    }

    pub fn ipv4(&self) -> Option<IpAddr> {
        self.neighbors
            .iter()
            .map(|neighbor| neighbor.ip)
            .find(IpAddr::is_ipv4)
    }
}
