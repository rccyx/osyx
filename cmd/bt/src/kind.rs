#[cfg(test)]
#[path = "../tests/unit/kind.rs"]
mod tests;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    Headphones,
    Speaker,
    Headset,
    Keyboard,
    Mouse,
    Controller,
    Phone,
    Computer,
    Watch,
    HearingAid,
    Sensor,
    Light,
    Television,
    Vehicle,
    Printer,
    #[default]
    Other,
}

#[derive(Clone, Copy)]
pub struct Classification<'a> {
    pub class: Option<u32>,
    pub appearance: Option<u16>,
    pub icon: Option<&'a str>,
}

impl Kind {
    pub fn classify(
        Classification {
            class,
            appearance,
            icon,
        }: Classification<'_>,
    ) -> Self {
        let appearance =
            appearance.map_or(Self::Other, Self::_appearance);
        if appearance != Self::Other {
            return appearance;
        }
        let class = class.map_or(Self::Other, Self::_class);
        if class != Self::Other {
            return class;
        }
        Self::_icon(icon.unwrap_or_default())
    }

    const fn _appearance(value: u16) -> Self {
        let category = value >> 6;
        let subtype = value & 63;
        match (category, subtype) {
            (1, _) => Self::Phone,
            (2, _) => Self::Computer,
            (3, _) => Self::Watch,
            (15, 1) => Self::Keyboard,
            (15, 2) => Self::Mouse,
            (15, 3 | 4) | (42, _) => Self::Controller,
            (21, _) => Self::Sensor,
            (22, _) => Self::Light,
            (33, _) => Self::Speaker,
            (35, _) => Self::Vehicle,
            (37, 1 | 3..=6) => Self::Headphones,
            (37, 2) => Self::Headset,
            (40, 1) => Self::Television,
            (41, _) => Self::HearingAid,
            _ => Self::Other,
        }
    }

    const fn _class(value: u32) -> Self {
        let major = (value >> 8) & 31;
        let minor = (value >> 2) & 63;
        match (major, minor) {
            (1, _) => Self::Computer,
            (2, _) => Self::Phone,
            (4, 1 | 2) => Self::Headset,
            (4, 5) => Self::Speaker,
            (4, 6) => Self::Headphones,
            (4, 8) => Self::Vehicle,
            (4, 12 | 13 | 15) => Self::Television,
            (5, 16..=31 | 48..=63) => Self::Keyboard,
            (5, 32..=47) => Self::Mouse,
            (5, 1 | 2) => Self::Controller,
            (6, value) if value & 32 != 0 => Self::Printer,
            _ => Self::Other,
        }
    }

    fn _icon(icon: &str) -> Self {
        match icon {
            "audio-headphones" => Self::Headphones,
            "audio-headset" | "audio-handsfree" => Self::Headset,
            "audio-speakers" => Self::Speaker,
            "input-keyboard" => Self::Keyboard,
            "input-mouse" => Self::Mouse,
            "input-gaming" => Self::Controller,
            "phone" => Self::Phone,
            "computer" => Self::Computer,
            "printer" => Self::Printer,
            "video-display" => Self::Television,
            _ => Self::Other,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Headphones => "Headphones",
            Self::Speaker => "Speaker",
            Self::Headset => "Headset",
            Self::Keyboard => "Keyboard",
            Self::Mouse => "Mouse",
            Self::Controller => "Controller",
            Self::Phone => "Phone",
            Self::Computer => "Computer",
            Self::Watch => "Watch",
            Self::HearingAid => "Hearing aid",
            Self::Sensor => "Sensor",
            Self::Light => "Light",
            Self::Television => "Television",
            Self::Vehicle => "Vehicle",
            Self::Printer => "Printer",
            Self::Other => "Bluetooth device",
        }
    }

    pub const fn icon(self) -> &'static str {
        match self {
            Self::Headphones | Self::Headset => "🎧",
            Self::Speaker => "🔊",
            Self::Keyboard => "⌨",
            Self::Mouse => "🖱",
            Self::Controller => "🎮",
            Self::Phone => "📱",
            Self::Computer => "💻",
            Self::Watch => "⌚",
            Self::HearingAid => "🦻",
            Self::Sensor => "📡",
            Self::Light => "💡",
            Self::Television => "📺",
            Self::Vehicle => "🚗",
            Self::Printer => "🖨",
            Self::Other => "◇",
        }
    }
}

pub const fn signal(rssi: i16) -> &'static str {
    match rssi {
        -55.. => "▂▄▆█",
        -70..=-56 => "▂▄▆·",
        -85..=-71 => "▂▄··",
        _ => "▂···",
    }
}
