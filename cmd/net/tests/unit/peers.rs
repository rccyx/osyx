use super::{_decode, _name};
use crate::wireless::link::error::Error;
use std::net::IpAddr;

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn ipv4_and_ipv6_neighbors_share_one_device_row() -> Outcome {
    let peers = _decode(br#"[
        {"dst":"fe80::1","lladdr":"12:34:56:78:9a:bc","state":["STALE"]},
        {"dst":"192.0.2.1","lladdr":"12:34:56:78:9a:bc","state":["REACHABLE"]},
        {"dst":"192.0.2.2","state":["FAILED"]}
    ]"#)?;
    assert_eq!(peers.len(), 1);
    let peer = peers.first().ok_or("neighbor missing")?;
    assert_eq!(peer.mac, "12:34:56:78:9a:bc");
    let ips: Vec<_> = peer
        .neighbors
        .iter()
        .map(|neighbor| neighbor.ip.to_string())
        .collect();
    assert_eq!(ips, ["192.0.2.1", "fe80::1"]);
    Ok(())
}

#[test]
fn neighbor_dump_that_isnt_json_is_an_error() {
    assert!(matches!(
        _decode(b"not json"),
        Err(Error::Decode { .. })
    ));
}

#[test]
fn getent_names_only_the_matching_address() -> Outcome {
    let ip: IpAddr = "192.0.2.7".parse()?;
    assert_eq!(
        _name("192.0.2.7 printer.lan", ip)?.as_deref(),
        Some("printer.lan")
    );
    assert_eq!(_name("192.0.2.8 other.lan", ip)?, None);
    assert_eq!(_name("192.0.2.7 192.0.2.7", ip)?, None);
    Ok(())
}

#[test]
fn malformed_getent_line_is_an_error() -> Outcome {
    let ip: IpAddr = "192.0.2.7".parse()?;
    assert!(matches!(
        _name("garbage", ip),
        Err(Error::Malformed {
            what: "getent line",
            ..
        })
    ));
    Ok(())
}
