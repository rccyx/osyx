use super::{Error, Reports, parse};

#[test]
fn status_matches_counters_to_each_peer()
-> Result<(), Box<dyn std::error::Error>> {
    let peers = parse(&Reports {
        endpoints: "alice=\t185.159.158.1:51820\nbob=\t(none)\n"
            .into(),
        handshakes: "bob=\t0\nalice=\t1700000000\n".into(),
        transfer: "bob=\t0\t0\nalice=\t1024\t2048\n".into(),
    })?;
    let [alice, bob] = peers.as_slice() else {
        return Err(format!(
            "expected two peers, got {}",
            peers.len()
        )
        .into());
    };
    assert_eq!(alice.public_key, "alice=");
    assert_eq!(alice.received, 1024);
    assert_eq!(alice.sent, 2048);
    assert_eq!(alice.handshake, 1_700_000_000);
    assert_eq!(bob.handshake, 0);
    Ok(())
}

#[test]
fn unparsable_counters_name_the_field() {
    let parsed = parse(&Reports {
        endpoints: "alice=\t(none)".into(),
        handshakes: "alice=\tyesterday".into(),
        transfer: "alice=\t0\t0".into(),
    });
    assert!(matches!(
        parsed,
        Err(Error::Number {
            field: "handshake timestamp",
            ..
        })
    ));
}

#[test]
fn short_rows_are_reported() {
    let parsed = parse(&Reports {
        endpoints: "alice=\t(none)".into(),
        handshakes: "alice=\t0".into(),
        transfer: "alice=\t1".into(),
    });
    assert!(matches!(parsed, Err(Error::Row { .. })));
}

#[test]
fn peers_appearing_mid_read_are_reported() {
    let parsed = parse(&Reports {
        endpoints: "alice=\t(none)".into(),
        handshakes: "mallory=\t0".into(),
        transfer: "alice=\t0\t0".into(),
    });
    assert!(matches!(parsed, Err(Error::Changed)));
}
