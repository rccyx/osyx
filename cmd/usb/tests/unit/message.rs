use super::_plain;

#[test]
fn the_bus_error_name_is_left_out() {
    assert_eq!(
        _plain(
            "can't format /dev/sda1: org.freedesktop.UDisks2.Error.\
             NotSupported: This partition cannot be modified"
        ),
        "can't format /dev/sda1: This partition cannot be modified"
    );
}

#[test]
fn a_normal_message_stays_the_same() {
    assert_eq!(_plain("/dev/sda is mounted"), "/dev/sda is mounted");
}
