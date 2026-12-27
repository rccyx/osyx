use super::_advertisement;
use crate::wireless::link::error::Error;

type Outcome = Result<(), Box<dyn std::error::Error>>;

const LINE: &str = concat!(
    "=;wlan0;IPv4;Printer;_ipp._tcp;local;",
    "printer.local;192.0.2.9;631;",
);

#[test]
fn resolved_avahi_line_yields_host_and_address() -> Outcome {
    let announced =
        _advertisement(LINE, "wlan0")?.ok_or("line skipped")?;
    assert_eq!(announced.hostname, "printer.local");
    assert_eq!(announced.address.to_string(), "192.0.2.9");
    Ok(())
}

#[test]
fn other_interfaces_and_unresolved_lines_are_skipped() -> Outcome {
    assert!(_advertisement(LINE, "wlan1")?.is_none());
    let browsing = "+;wlan0;IPv4;Printer;_ipp._tcp;local";
    assert!(_advertisement(browsing, "wlan0")?.is_none());
    Ok(())
}

#[test]
fn malformed_avahi_line_is_an_error() {
    let truncated =
        "=;wlan0;IPv4;Printer;_ipp._tcp;local;printer.local;nope";
    assert!(matches!(
        _advertisement(truncated, "wlan0"),
        Err(Error::Malformed { .. })
    ));
}

#[test]
fn txt_records_carry_the_model_and_the_service_type() -> Outcome {
    let line = concat!(
        "=;wlan0;IPv4;Living Room;_googlecast._tcp;local;",
        "cast.local;192.0.2.30;8009;",
        "\"id=abc\" \"md=Chromecast Ultra\" \"fn=Living Room\"",
    );
    let announced =
        _advertisement(line, "wlan0")?.ok_or("line skipped")?;
    assert_eq!(announced.service, "_googlecast._tcp");
    assert_eq!(announced.model.as_deref(), Some("Chromecast Ultra"));
    Ok(())
}
