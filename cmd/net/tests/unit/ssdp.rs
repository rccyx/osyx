use super::{endpoint, response};
use std::net::SocketAddr;

type Outcome = Result<(), Box<dyn std::error::Error>>;

const REPLY: &str = concat!(
    "HTTP/1.1 200 OK\r\n",
    "CACHE-CONTROL: max-age=1800\r\n",
    "Location: http://192.0.2.20:49152/description.xml\r\n",
    "ST: upnp:rootdevice\r\n\r\n",
);

#[test]
fn a_reply_points_at_its_own_description() -> Outcome {
    let from: SocketAddr = "192.0.2.20:1900".parse()?;
    let found = endpoint(REPLY, from).ok_or("no endpoint")?;
    assert_eq!(found.host.to_string(), "192.0.2.20");
    assert_eq!(found.port, 49152);
    assert_eq!(found.path, "/description.xml");
    Ok(())
}

#[test]
fn a_reply_pointing_elsewhere_is_ignored() -> Outcome {
    let stranger: SocketAddr = "192.0.2.99:1900".parse()?;
    assert!(endpoint(REPLY, stranger).is_none());
    let from: SocketAddr = "192.0.2.20:1900".parse()?;
    let secure = REPLY.replace("http://", "https://");
    assert!(endpoint(&secure, from).is_none());
    let named = REPLY.replace("192.0.2.20:49152", "tv.lan");
    assert!(endpoint(&named, from).is_none());
    Ok(())
}

#[test]
fn a_bare_host_defaults_to_port_80() -> Outcome {
    let from: SocketAddr = "192.0.2.20:1900".parse()?;
    let bare = REPLY
        .replace("192.0.2.20:49152/description.xml", "192.0.2.20");
    let found = endpoint(&bare, from).ok_or("no endpoint")?;
    assert_eq!(found.port, 80);
    assert_eq!(found.path, "/");
    Ok(())
}

#[test]
fn a_description_yields_name_maker_and_model() -> Outcome {
    let raw = concat!(
        "HTTP/1.0 200 OK\r\nContent-Type: text/xml\r\n\r\n",
        "<root><device>",
        "<deviceType>urn:schemas-upnp-org:device:MediaRenderer:1",
        "</deviceType>",
        "<friendlyName>Living Room</friendlyName>",
        "<manufacturer>Sony &amp; Co</manufacturer>",
        "<modelName> BRAVIA KD-55 </modelName>",
        "</device></root>",
    );
    let found = response(raw.as_bytes()).ok_or("no description")?;
    assert_eq!(found.name.as_deref(), Some("Living Room"));
    assert_eq!(found.maker.as_deref(), Some("Sony & Co"));
    assert_eq!(found.model.as_deref(), Some("BRAVIA KD-55"));
    assert!(
        found.device_type.is_some_and(|kind| kind.contains("Media"))
    );
    Ok(())
}

#[test]
fn a_refused_description_is_absent() {
    let raw = b"HTTP/1.0 404 Not Found\r\n\r\n<friendlyName>x</friendlyName>";
    assert!(response(raw).is_none());
    assert!(response(b"garbage").is_none());
}
