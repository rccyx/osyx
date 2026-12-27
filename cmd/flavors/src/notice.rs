pub fn warn(text: &str) {
    eprintln!("flavors: {}", tui::escape_control(text));
}
