use super::error::{AddressesSnafu, Error, ProbeSnafu, SocketSnafu};
use nix::ifaddrs::getifaddrs;
use snafu::{IntoError, ResultExt};
use std::{
    io::ErrorKind,
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    time::Duration,
};
use tokio::{net::UdpSocket, time::sleep};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Subnet {
    pub own: Ipv4Addr,
    pub prefix: u8,
}

// a /22 holds 1022 hosts, a wider network only gets the block around us
const WIDEST: u8 = 22;
// /31 and /32 are point to point links, there's nobody else to find
const NARROWEST: u8 = 30;
const BATCH: usize = 64;
const PACE: Duration = Duration::from_millis(25);
// the kernel's first ARP request goes out at once and most hosts answer
// in milliseconds, slower ones show up on the next refresh
const SETTLE: Duration = Duration::from_secs(1);
// the discard port, the datagram only exists to make the kernel resolve
// the neighbor, so nothing has to listen
const DISCARD: u16 = 9;

pub(super) fn subnet(
    interface: &str,
) -> Result<Option<Subnet>, Error> {
    let found = getifaddrs()
        .context(AddressesSnafu)?
        .filter(|entry| entry.interface_name == interface)
        .find_map(|entry| {
            let own = entry.address?.as_sockaddr_in()?.ip();
            let mask = entry.netmask?.as_sockaddr_in()?.ip();
            let ones = u32::from(mask).count_ones();
            let prefix = u8::try_from(ones).ok()?;
            Some(Subnet { own, prefix })
        });
    Ok(found)
}

pub(super) fn hosts(subnet: Subnet) -> Vec<Ipv4Addr> {
    if subnet.prefix > NARROWEST {
        return Vec::new();
    }
    let span =
        u32::from(32_u8.saturating_sub(subnet.prefix.max(WIDEST)));
    let own = u32::from(subnet.own);
    let base = own & u32::MAX.checked_shl(span).unwrap_or(0);
    let size = 1_u32.checked_shl(span).unwrap_or(0);
    (1..size.saturating_sub(1))
        .map(|offset| base | offset)
        .filter(|host| *host != own)
        .map(Ipv4Addr::from)
        .collect()
}

// the count of probed hosts, so an empty answer can be told apart from a
// sweep that never ran
pub(super) async fn sweep(subnet: Subnet) -> Result<u32, Error> {
    let socket = UdpSocket::bind(SocketAddrV4::new(subnet.own, 0))
        .await
        .context(SocketSnafu {
            address: subnet.own,
        })?;
    let hosts = hosts(subnet);
    for batch in hosts.chunks(BATCH) {
        for host in batch {
            _probe(&socket, *host).await?;
        }
        sleep(PACE).await;
    }
    sleep(SETTLE).await;
    Ok(u32::try_from(hosts.len()).unwrap_or(u32::MAX))
}

async fn _probe(
    socket: &UdpSocket,
    host: Ipv4Addr,
) -> Result<(), Error> {
    let target = SocketAddr::from((host, DISCARD));
    match socket.send_to(&[], target).await {
        Ok(_sent) => Ok(()),
        // the kernel already failed to resolve this address, so the
        // host is absent, which is the answer the sweep is after
        Err(error) if error.kind() == ErrorKind::HostUnreachable => {
            Ok(())
        }
        Err(source) => Err(ProbeSnafu { target }.into_error(source)),
    }
}

#[cfg(test)]
#[path = "../../../../tests/unit/sweep.rs"]
mod tests;
