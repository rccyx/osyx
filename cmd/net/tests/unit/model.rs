use super::{
    Error, LinkState, Security, Signal, Snapshot, Ssid, signal_bars,
    validate_ssid,
};

#[test]
fn ssid_validation_counts_bytes_not_characters() {
    assert!(validate_ssid(&"a".repeat(32)).is_ok());
    assert!(validate_ssid(&"é".repeat(16)).is_ok());
    assert!(matches!(
        validate_ssid(&"é".repeat(17)),
        Err(Error::SsidLength { length: 34 })
    ));
    assert!(matches!(
        validate_ssid(""),
        Err(Error::SsidLength { length: 0 })
    ));
    assert!(matches!(validate_ssid("a\nb"), Err(Error::SsidControl)));
}

#[test]
fn no_device_is_not_a_successful_observation() {
    assert!(matches!(
        Snapshot::default().device(None),
        Err(Error::NoInterface)
    ));
}

#[test]
fn missing_saved_profile_names_the_ssid() {
    let snapshot = Snapshot::default();
    let lookup = snapshot.saved(Ssid {
        name: "Home",
        security: None,
    });
    assert!(
        matches!(lookup, Err(Error::UnknownSaved { ssid }) if ssid == "Home")
    );
}

#[test]
fn unavailable_signal_has_no_filled_bars() {
    assert_eq!(signal_bars(None), "····");
    assert_eq!(signal_bars(Some(Signal::Dbm(-4200))), "▂▄▆█");
    assert_eq!(signal_bars(Some(Signal::Dbm(-9500))), "▂···");
}

#[test]
fn security_round_trips_through_daemon_names() {
    for name in ["open", "psk", "8021x", "wep", "owe"] {
        assert_eq!(Security::parse(name).as_str(), name);
    }
    let unknown = Security::parse("wpa3-future");
    assert_eq!(unknown, Security::Unknown("wpa3-future".into()));
    assert_eq!(unknown.as_str(), "wpa3-future");
}

#[test]
fn roaming_counts_as_connected_and_as_a_transition() {
    let roaming = LinkState::parse("roaming");
    assert!(roaming.is_connected());
    assert!(roaming.is_transition());
    assert!(!LinkState::parse("disconnected").is_connected());
    assert_eq!(
        LinkState::parse("weird"),
        LinkState::Other("weird".into())
    );
}
