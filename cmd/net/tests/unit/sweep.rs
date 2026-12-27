use super::{Subnet, hosts};
use std::net::Ipv4Addr;

#[test]
fn a_slash_24_probes_everyone_but_us() {
    let own = Ipv4Addr::new(192, 0, 2, 10);
    let probed = hosts(Subnet { own, prefix: 24 });
    assert_eq!(probed.len(), 253);
    assert_eq!(probed.first(), Some(&Ipv4Addr::new(192, 0, 2, 1)));
    assert_eq!(probed.last(), Some(&Ipv4Addr::new(192, 0, 2, 254)));
    assert!(!probed.contains(&own));
}

#[test]
fn a_wide_network_only_sweeps_the_slash_22_around_us() {
    let own = Ipv4Addr::new(10, 20, 6, 9);
    let probed = hosts(Subnet { own, prefix: 16 });
    assert_eq!(probed.len(), 1021);
    assert_eq!(probed.first(), Some(&Ipv4Addr::new(10, 20, 4, 1)));
    assert_eq!(probed.last(), Some(&Ipv4Addr::new(10, 20, 7, 254)));
}

#[test]
fn point_to_point_links_have_nobody_to_sweep() {
    let own = Ipv4Addr::new(192, 0, 2, 1);
    assert!(hosts(Subnet { own, prefix: 31 }).is_empty());
    assert!(hosts(Subnet { own, prefix: 32 }).is_empty());
}
