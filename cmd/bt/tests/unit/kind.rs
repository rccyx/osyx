use super::{Classification, Kind, signal};

#[test]
fn appearance_precedes_class_and_icon() {
    assert_eq!(
        Kind::classify(Classification {
            class: Some(0x0404),
            appearance: Some(0x03c2),
            icon: Some("phone")
        }),
        Kind::Mouse
    );
    assert_eq!(
        Kind::classify(Classification {
            class: Some(0x0418),
            appearance: None,
            icon: Some("phone")
        }),
        Kind::Headphones
    );
    assert_eq!(
        Kind::classify(Classification {
            class: None,
            appearance: None,
            icon: Some("input-gaming")
        }),
        Kind::Controller
    );
    assert_eq!(
        Kind::classify(Classification {
            class: None,
            appearance: None,
            icon: None
        }),
        Kind::Other
    );
}

#[test]
fn signal_boundaries() {
    assert_eq!(signal(-55), "▂▄▆█");
    assert_eq!(signal(-56), "▂▄▆·");
    assert_eq!(signal(-70), "▂▄▆·");
    assert_eq!(signal(-71), "▂▄··");
    assert_eq!(signal(-85), "▂▄··");
    assert_eq!(signal(-86), "▂···");
}
