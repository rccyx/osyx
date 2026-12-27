use super::{_isolation, kind};
use crate::model::{Isolation, Kind, Neighbor, Peer};

type Outcome = Result<(), Box<dyn std::error::Error>>;

fn _peer(
    mac: &str,
    ips: &[&str],
) -> Result<Peer, Box<dyn std::error::Error>> {
    let neighbors = ips
        .iter()
        .map(|ip| {
            Ok(Neighbor {
                ip: ip.parse()?,
                state: vec!["REACHABLE".into()],
                confirmed_secs: None,
            })
        })
        .collect::<Result<Vec<_>, std::net::AddrParseError>>()?;
    Ok(Peer::new(mac.into(), neighbors))
}

fn _gateway(
    ips: &[&str],
) -> Result<Peer, Box<dyn std::error::Error>> {
    let mut gateway = _peer("aa:aa:aa:aa:aa:aa", ips)?;
    gateway.gateway = true;
    Ok(gateway)
}

#[test]
fn a_gateway_answering_for_many_addresses_is_proxying() -> Outcome {
    let gateway = _gateway(&["192.0.2.1", "192.0.2.7", "192.0.2.9"])?;
    assert_eq!(
        _isolation(&[gateway], Some(253)),
        Some(Isolation::Proxied)
    );
    Ok(())
}

#[test]
fn a_full_sweep_that_only_finds_the_gateway_is_silent() -> Outcome {
    let gateway = _gateway(&["192.0.2.1"])?;
    let peers = [gateway];
    assert_eq!(
        _isolation(&peers, Some(253)),
        Some(Isolation::Silent)
    );
    assert_eq!(_isolation(&peers, Some(2)), None);
    assert_eq!(_isolation(&peers, None), None);
    Ok(())
}

#[test]
fn other_devices_mean_nothing_is_hidden() -> Outcome {
    let peers = [
        _gateway(&["192.0.2.1"])?,
        _peer("bb:bb:bb:bb:bb:bb", &["192.0.2.5"])?,
    ];
    assert_eq!(_isolation(&peers, Some(253)), None);
    Ok(())
}

#[test]
fn hints_settle_on_a_kind() {
    assert_eq!(
        kind::guess(["_ipp._tcp", "Office.local"]),
        Kind::Printer
    );
    assert_eq!(
        kind::guess(["Chromecast", "_googlecast._tcp"]),
        Kind::Tv
    );
    assert_eq!(kind::guess(["Johns-iPhone.local"]), Kind::Phone);
    assert_eq!(kind::guess(["iPad.local"]), Kind::Tablet);
    assert_eq!(kind::guess(["_workstation._tcp"]), Kind::Computer);
    assert_eq!(
        kind::guess([
            "urn:schemas-upnp-org:device:InternetGatewayDevice:1"
        ]),
        Kind::Router
    );
    assert_eq!(kind::guess(["mystery.local"]), Kind::Unknown);
}
