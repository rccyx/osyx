use crate::model;
use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "net", about = "Wi-Fi browser and controls")]
pub(super) struct Args {
    #[arg(
        long,
        short = 'i',
        global = true,
        value_name = "INTERFACE"
    )]
    pub device: Option<String>,
    // replaces the search of distro package paths for the IEEE list
    #[arg(long = "oui", global = true, value_name = "PATH")]
    pub registry: Option<PathBuf>,
    #[command(subcommand)]
    pub command: Option<Action>,
}

#[derive(Subcommand)]
pub(super) enum Action {
    Status,
    Scan,
    Devices,
    Connect {
        ssid: String,
        #[arg(long)]
        hidden: bool,
        #[arg(long, value_enum)]
        security: Option<Security>,
    },
    Disconnect,
    On,
    Off,
    Known,
    Forget {
        ssid: String,
        #[arg(long, value_enum)]
        security: Option<Security>,
        #[arg(long)]
        yes: bool,
    },
    Autoconnect {
        ssid: String,
        #[arg(value_enum)]
        power: Power,
        #[arg(long, value_enum)]
        security: Option<Security>,
    },
    Qr {
        #[arg(long, value_name = "DIR")]
        state_dir: Option<PathBuf>,
    },
}

#[derive(Clone, Copy, ValueEnum)]
pub(super) enum Security {
    Open,
    Psk,
    #[value(name = "8021x")]
    Enterprise,
    Wep,
    Owe,
}

#[derive(Clone, Copy, ValueEnum)]
pub(super) enum Power {
    On,
    Off,
}

impl From<Security> for model::Security {
    fn from(security: Security) -> Self {
        match security {
            Security::Open => Self::Open,
            Security::Psk => Self::Psk,
            Security::Enterprise => Self::Enterprise,
            Security::Wep => Self::Wep,
            Security::Owe => Self::Owe,
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/cli.rs"]
mod tests;
