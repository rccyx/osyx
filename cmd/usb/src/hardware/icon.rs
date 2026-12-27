pub const USB: &str = "";
pub const DRIVE: &str = "";
pub const KEYBOARD: &str = "";
pub const CAMERA: &str = "";
pub const AUDIO: &str = "";
pub const WIRELESS: &str = "";
pub const MOUSE: &str = "󰍽";
pub const PRINTER: &str = "";

pub fn prefix(glyph: &str, enabled: bool) -> String {
    if enabled {
        format!("{glyph} ")
    } else {
        String::new()
    }
}
