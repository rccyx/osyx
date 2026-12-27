use super::error::{
    Error, FetchSnafu, ProbeSnafu, RepliesSnafu, SocketSnafu,
    StalledSnafu, TaskSnafu,
};
use snafu::{IntoError, ResultExt};
use std::{
    collections::HashMap,
    io,
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpStream, UdpSocket},
    task::{JoinError, JoinSet},
    time::{Instant, timeout, timeout_at},
};

#[derive(Clone, Debug, Default)]
pub(super) struct Description {
    pub name: Option<String>,
    pub maker: Option<String>,
    pub model: Option<String>,
    pub device_type: Option<String>,
}

// one device failing to describe itself leaves the others usable, so
// the first failure rides along instead of failing the whole search
pub(super) struct Sighting {
    pub described: HashMap<Ipv4Addr, Description>,
    pub failure: Option<Error>,
}

pub(super) struct Endpoint {
    pub host: Ipv4Addr,
    pub port: u16,
    pub path: String,
    pub location: String,
}

struct Fetched {
    host: Ipv4Addr,
    result: Result<Option<Description>, Error>,
}

const GROUP: SocketAddrV4 =
    SocketAddrV4::new(Ipv4Addr::new(239, 255, 255, 250), 1900);
const SEARCH: &str = concat!(
    "M-SEARCH * HTTP/1.1\r\n",
    "HOST: 239.255.255.250:1900\r\n",
    "MAN: \"ssdp:discover\"\r\n",
    "MX: 1\r\n",
    "ST: ssdp:all\r\n\r\n",
);
// MX 1 tells devices to answer within a second
const LISTEN: Duration = Duration::from_millis(1500);
const FETCH: Duration = Duration::from_secs(1);
const DEVICES: usize = 32;
const REPLY_BYTES: usize = 2048;
const BODY_BYTES: u64 = 64 * 1024;
const HTTP: u16 = 80;

// binding to our own address makes Linux send the multicast out of the
// interface that owns it, no IP_MULTICAST_IF needed
pub(super) async fn discover(
    own: Ipv4Addr,
) -> Result<Sighting, Error> {
    let socket = UdpSocket::bind(SocketAddrV4::new(own, 0))
        .await
        .context(SocketSnafu { address: own })?;
    socket.send_to(SEARCH.as_bytes(), GROUP).await.context(
        ProbeSnafu {
            target: SocketAddr::V4(GROUP),
        },
    )?;
    let endpoints = _listen(&socket).await?;
    Ok(_describe_all(endpoints).await)
}

// only plain HTTP on the address that answered is fetched, a reply
// can't send us anywhere else on the network
pub(super) fn endpoint(
    reply: &str,
    from: SocketAddr,
) -> Option<Endpoint> {
    let SocketAddr::V4(from) = from else {
        return None;
    };
    let location = reply.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case("location")
            .then(|| value.trim())
    })?;
    let rest = location.strip_prefix("http://")?;
    let (authority, path) =
        rest.split_once('/').unwrap_or((rest, ""));
    let (host, port) = match authority.split_once(':') {
        Some((host, port)) => (host, port.parse().ok()?),
        None => (authority, HTTP),
    };
    let host: Ipv4Addr = host.parse().ok()?;
    (host == *from.ip()).then(|| Endpoint {
        host,
        port,
        path: format!("/{path}"),
        location: location.to_owned(),
    })
}

// any status but 200 is the device saying it has no description
pub(super) fn response(raw: &[u8]) -> Option<Description> {
    let text = String::from_utf8_lossy(raw);
    let (head, body) = text.split_once("\r\n\r\n")?;
    let status = head.lines().next()?.split_whitespace().nth(1)?;
    (status == "200").then(|| Description {
        name: _tag(body, "friendlyName"),
        maker: _tag(body, "manufacturer"),
        model: _tag(body, "modelName"),
        device_type: _tag(body, "deviceType"),
    })
}

async fn _listen(socket: &UdpSocket) -> Result<Vec<Endpoint>, Error> {
    let start = Instant::now();
    let deadline = start.checked_add(LISTEN).unwrap_or(start);
    let mut buffer = [0_u8; REPLY_BYTES];
    let mut endpoints: Vec<Endpoint> = Vec::new();
    while endpoints.len() < DEVICES {
        let received =
            timeout_at(deadline, socket.recv_from(&mut buffer));
        // the deadline passing is the end of the replies
        let Ok(received) = received.await else {
            break;
        };
        let (length, from) = received.context(RepliesSnafu)?;
        let reply = buffer.get(..length).unwrap_or_default();
        let found = endpoint(&String::from_utf8_lossy(reply), from);
        _admit(&mut endpoints, found);
    }
    Ok(endpoints)
}

// a device answers once per service it offers, the first location wins
fn _admit(endpoints: &mut Vec<Endpoint>, found: Option<Endpoint>) {
    let Some(found) = found else {
        return;
    };
    if !endpoints.iter().any(|known| known.host == found.host) {
        endpoints.push(found);
    }
}

async fn _describe_all(endpoints: Vec<Endpoint>) -> Sighting {
    let mut fetches = JoinSet::new();
    for endpoint in endpoints {
        fetches.spawn(async move {
            let host = endpoint.host;
            let result = _fetch(endpoint).await;
            Fetched { host, result }
        });
    }
    let mut sighting = Sighting {
        described: HashMap::new(),
        failure: None,
    };
    while let Some(joined) = fetches.join_next().await {
        _record(&mut sighting, joined);
    }
    sighting
}

fn _record(
    sighting: &mut Sighting,
    joined: Result<Fetched, JoinError>,
) {
    let Fetched { host, result } = match joined {
        Ok(fetched) => fetched,
        Err(source) => {
            sighting
                .failure
                .get_or_insert_with(|| TaskSnafu.into_error(source));
            return;
        }
    };
    match result {
        Ok(Some(description)) => {
            sighting.described.insert(host, description);
        }
        Ok(None) => (),
        Err(error) => {
            sighting.failure.get_or_insert(error);
        }
    }
}

async fn _fetch(
    endpoint: Endpoint,
) -> Result<Option<Description>, Error> {
    let location = endpoint.location.clone();
    let body = timeout(FETCH, _get(&endpoint))
        .await
        .context(StalledSnafu {
            location: &location,
        })?
        .context(FetchSnafu { location })?;
    Ok(response(&body))
}

async fn _get(endpoint: &Endpoint) -> io::Result<Vec<u8>> {
    let target = (endpoint.host, endpoint.port);
    let mut stream = TcpStream::connect(target).await?;
    // HTTP/1.0 keeps the body unchunked and the server closes after it
    let request = format!(
        "GET {} HTTP/1.0\r\nHost: {}:{}\r\nConnection: close\r\n\r\n",
        endpoint.path, endpoint.host, endpoint.port
    );
    stream.write_all(request.as_bytes()).await?;
    let mut response = Vec::new();
    stream.take(BODY_BYTES).read_to_end(&mut response).await?;
    Ok(response)
}

fn _tag(xml: &str, name: &str) -> Option<String> {
    let open = format!("<{name}>");
    let close = format!("</{name}>");
    let start = xml.find(&open)?.checked_add(open.len())?;
    let rest = xml.get(start..)?;
    let value = rest.get(..rest.find(&close)?)?.trim();
    (!value.is_empty()).then(|| _unescape(value))
}

fn _unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
#[path = "../../../../tests/unit/ssdp.rs"]
mod tests;
