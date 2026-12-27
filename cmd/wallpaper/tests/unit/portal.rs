use super::_picture;
use std::{collections::HashMap, path::PathBuf};
use zbus::Variant;

#[test]
fn a_picture_with_a_space_in_its_name() {
    let file = _picture("file:///home/a%20b.png", &HashMap::new());
    assert_eq!(file, Some(PathBuf::from("/home/a b.png")));
}

#[test]
fn only_files_on_this_machine() {
    let file = _picture("https://example.com/a.png", &HashMap::new());
    assert_eq!(file, None);
}

#[test]
fn the_lock_screen_is_left_alone() {
    let options = HashMap::from([(
        "set-on".to_owned(),
        Variant::from("lockscreen"),
    )]);
    assert_eq!(_picture("file:///home/a.png", &options), None);
}
