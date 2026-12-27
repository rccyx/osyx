use clap::{Parser, ValueEnum};

#[derive(Clone, Copy, Debug, Parser)]
#[command(
    name = "record",
    about = "Toggle a Wayland screen recording"
)]
pub struct Args {
    #[arg(value_enum)]
    pub target: Option<Target>,
    #[arg(long)]
    pub mic: bool,
    #[arg(long)]
    pub desktop: bool,
    #[arg(long, value_enum, value_name = "HEIGHT")]
    pub res: Option<Resolution>,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Target {
    Region,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Resolution {
    #[value(name = "320")]
    P320,
    #[value(name = "480")]
    P480,
    #[value(name = "720")]
    P720,
    #[value(name = "1080")]
    P1080,
    #[value(name = "2048")]
    P2048,
}

impl Resolution {
    pub const fn height(self) -> u32 {
        match self {
            Self::P320 => 320,
            Self::P480 => 480,
            Self::P720 => 720,
            Self::P1080 => 1080,
            Self::P2048 => 2048,
        }
    }
}

#[cfg(test)]
#[path = "../tests/unit/cli.rs"]
mod tests;
