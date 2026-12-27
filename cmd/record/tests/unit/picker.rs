use super::*;

fn _devices() -> [Device; 3] {
    [
        Device {
            name: "alsa_input.pci".into(),
            label: "Built-in audio".into(),
            muted: false,
        },
        Device {
            name: "alsa_input.usb-Razer".into(),
            label: "Razer Kiyo".into(),
            muted: false,
        },
        Device {
            name: "alsa_input.usb-Vocaster".into(),
            label: "Vocaster One".into(),
            muted: false,
        },
    ]
}

fn _key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

#[test]
fn selects_exact_device_after_navigation() {
    let devices = _devices();
    let mut picker = Picker::new("Select microphone", &devices);
    picker._input(_key(KeyCode::Down));
    picker._input(_key(KeyCode::Down));
    assert_eq!(
        picker._input(_key(KeyCode::Enter)),
        Choice::Select("alsa_input.usb-Vocaster".into())
    );
}

#[test]
fn filters_devices_by_label_and_preserves_source_name() {
    let devices = _devices();
    let mut picker = Picker::new("Select microphone", &devices);
    for character in "VOCASTER".chars() {
        picker._input(_key(KeyCode::Char(character)));
    }
    assert_eq!(
        picker._input(_key(KeyCode::Enter)),
        Choice::Select("alsa_input.usb-Vocaster".into())
    );
}

#[test]
fn empty_search_does_not_select_a_device() {
    let devices = _devices();
    let mut picker = Picker::new("Select microphone", &devices);
    picker._input(_key(KeyCode::Char('q')));
    assert_eq!(picker._input(_key(KeyCode::Enter)), Choice::Continue);
    picker._input(_key(KeyCode::Backspace));
    assert_eq!(
        picker._input(_key(KeyCode::Enter)),
        Choice::Select("alsa_input.pci".into())
    );
}

#[test]
fn escape_cancels_selection() {
    let devices = _devices();
    let mut picker = Picker::new("Select microphone", &devices);
    assert_eq!(picker._input(_key(KeyCode::Esc)), Choice::Cancel);
}

#[test]
fn ctrl_c_cancels_selection() {
    let devices = _devices();
    let mut picker = Picker::new("Select microphone", &devices);
    assert_eq!(
        picker._input(KeyEvent::new(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL
        )),
        Choice::Cancel
    );
}

#[test]
fn filters_by_source_id_when_labels_are_not_unique() {
    let devices = _devices();
    let mut picker = Picker::new("Select microphone", &devices);
    for character in "usb-vocaster".chars() {
        picker._input(_key(KeyCode::Char(character)));
    }
    assert_eq!(
        picker._input(_key(KeyCode::Enter)),
        Choice::Select("alsa_input.usb-Vocaster".into())
    );
}
