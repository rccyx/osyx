mod error;
pub mod icon;

use error::{EntrySnafu, ReadDirSnafu};
use snafu::ResultExt;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub use error::Error;

#[derive(Clone, Debug)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub manufacturer: String,
    pub serial: String,
    pub vendor: String,
    pub product: String,
    pub version: String,
    pub speed: String,
    pub class: String,
    pub power: String,
    pub interfaces: Vec<Interface>,
    pub root: bool,
}

#[derive(Clone, Debug)]
pub struct Interface {
    pub id: String,
    pub class: String,
    pub driver: String,
}

const SYS: &str = "/sys/bus/usb/devices";

// first match wins, so storage, video and audio beat HID on composite devices
const CLASS_ICONS: [(&str, &str); 7] = [
    ("Mass storage", icon::DRIVE),
    ("Video", icon::CAMERA),
    ("Audio", icon::AUDIO),
    ("HID", icon::KEYBOARD),
    ("Wireless", icon::WIRELESS),
    ("Communications", icon::WIRELESS),
    ("Printer", icon::PRINTER),
];

pub fn list() -> Result<Vec<Device>, Error> {
    read(Path::new(SYS))
}

pub fn read(root: &Path) -> Result<Vec<Device>, Error> {
    let entries: Vec<PathBuf> = fs::read_dir(root)
        .context(ReadDirSnafu { path: root })?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<_>>()
        .context(EntrySnafu { path: root })?;
    let mut devices: Vec<Device> = entries
        .iter()
        .filter_map(|path| _device(path, &entries))
        .collect();
    devices.sort_by(|a, b| _order(a).cmp(&_order(b)));
    Ok(devices)
}

pub fn tree_label(device: &Device, show_icons: bool) -> String {
    if device.root {
        return format!(
            "Bus {} · {} Mb/s",
            device.id.trim_start_matches("usb"),
            device.speed
        );
    }
    let depth = device.id.matches('.').count();
    format!(
        "{}├─ {} {}{}",
        "  ".repeat(depth),
        device.id,
        icon::prefix(device.icon(), show_icons),
        device.name
    )
}

impl Device {
    pub fn icon(&self) -> &'static str {
        if self.root || self._has("Hub") {
            return icon::USB;
        }
        let glyph = CLASS_ICONS
            .iter()
            .find(|(class, _)| self._has(class))
            .map_or(icon::USB, |(_, glyph)| *glyph);
        if glyph == icon::KEYBOARD
            && self.name.to_lowercase().contains("mouse")
        {
            return icon::MOUSE;
        }
        glyph
    }

    pub fn details(&self) -> Vec<String> {
        let mut lines = vec![
            self.name.clone(),
            format!("Type           {}", self.class),
            format!(
                "Manufacturer   {}",
                _present(&self.manufacturer)
            ),
            format!("Serial         {}", _present(&self.serial)),
            format!(
                "VID:PID        {}:{}",
                self.vendor, self.product
            ),
            format!("USB version    {}", _present(&self.version)),
            format!("Link speed     {} Mb/s", _present(&self.speed)),
            format!("Bus / port     {}", self.id),
            format!("Power          {}", _present(&self.power)),
            String::new(),
            "Interfaces".into(),
        ];
        lines.extend(self.interfaces.iter().map(|i| {
            format!("{}  {}  {}", i.id, i.class, _present(&i.driver))
        }));
        lines
    }

    fn _has(&self, class: &str) -> bool {
        self.class == class
            || self.interfaces.iter().any(|i| i.class == class)
    }
}

fn _device(path: &Path, entries: &[PathBuf]) -> Option<Device> {
    let id = path.file_name()?.to_str()?;
    let vendor = _text(path, "idVendor");
    let product = _text(path, "idProduct");
    if vendor.is_empty() || product.is_empty() {
        return None;
    }
    let interfaces: Vec<_> = entries
        .iter()
        .filter_map(|entry| _interface(entry, id))
        .collect();
    let class =
        _device_class(&_text(path, "bDeviceClass"), &interfaces);
    let name = _text(path, "product");
    Some(Device {
        id: id.into(),
        name: if name.is_empty() {
            format!("{vendor}:{product}")
        } else {
            name
        },
        manufacturer: _text(path, "manufacturer"),
        serial: _text(path, "serial"),
        version: _text(path, "version"),
        speed: _text(path, "speed"),
        power: _text(path, "power/runtime_status"),
        vendor,
        product,
        class,
        interfaces,
        root: id.starts_with("usb"),
    })
}

// classes 00 and ef defer to the interfaces, so composite devices
// report every interface class instead of a generic label
fn _device_class(code: &str, interfaces: &[Interface]) -> String {
    if code != "00" && code != "ef" {
        return _class(code).into();
    }
    let mut names: Vec<&str> =
        interfaces.iter().map(|i| i.class.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    if names.is_empty() {
        "USB device".into()
    } else {
        names.join(" + ")
    }
}

fn _order(device: &Device) -> (Option<&str>, bool, &str) {
    (
        device.id.trim_start_matches("usb").split('-').next(),
        !device.root,
        &device.id,
    )
}

fn _interface(path: &Path, device: &str) -> Option<Interface> {
    let id = path.file_name()?.to_str()?;
    let (parent, _) = id.split_once(':')?;
    if parent != device {
        return None;
    }
    let class = _class(&_text(path, "bInterfaceClass"));
    let driver = fs::read_link(path.join("driver"))
        .ok()
        .and_then(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_default();
    Some(Interface {
        id: id.into(),
        class: class.into(),
        driver,
    })
}

fn _text(path: &Path, file: &str) -> String {
    fs::read_to_string(path.join(file))
        .map(|value| value.trim().to_owned())
        .unwrap_or_default()
}

const fn _present(value: &str) -> &str {
    if value.is_empty() { "-" } else { value }
}

fn _class(code: &str) -> &'static str {
    match code {
        "01" => "Audio",
        "02" | "0a" => "Communications",
        "03" => "HID",
        "05" => "Physical",
        "06" => "Imaging",
        "07" => "Printer",
        "08" => "Mass storage",
        "09" => "Hub",
        "0b" => "Smart card",
        "0d" => "Content security",
        "0e" => "Video",
        "0f" => "Healthcare",
        "10" => "Audio/video",
        "11" => "Billboard",
        "12" => "USB-C bridge",
        "dc" => "Diagnostic",
        "e0" => "Wireless",
        "fe" => "Application",
        "ff" => "Vendor-specific",
        _ => "USB device",
    }
}

#[cfg(test)]
#[path = "../../tests/unit/hardware.rs"]
mod tests;
