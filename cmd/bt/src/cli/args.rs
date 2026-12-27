use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(version, about)]
pub(super) struct Args {
    /// Adapter name or Bluetooth address.
    #[arg(short = 'i', long, global = true)]
    pub adapter: Option<String>,
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand)]
pub(super) enum Command {
    /// List adapters.
    Adapters,
    /// Show the selected adapter and its connected devices.
    Status,
    /// Discover nearby devices for a bounded interval.
    Scan {
        #[arg(
            short,
            long,
            default_value_t = 15,
            value_parser = clap::value_parser!(u64).range(1..=120)
        )]
        seconds: u64,
    },
    /// List saved devices including offline devices.
    Paired,
    /// Read device details and supported information characteristics.
    Info { device: String },
    /// Pair a device.
    Pair { device: String },
    /// Pair if necessary and connect a device.
    Connect { device: String },
    /// Disconnect a device.
    Disconnect { device: String },
    /// Forget a device and its pairing keys.
    Forget {
        device: String,
        #[arg(long)]
        yes: bool,
    },
    /// Set a local alias (empty name restores the original alias).
    Rename { device: String, name: String },
    /// Change device trust.
    Trust { device: String, state: Switch },
    /// Block a device.
    Block { device: String },
    /// Unblock a device.
    Unblock { device: String },
    /// Enable Bluetooth.
    On,
    /// Disable Bluetooth.
    Off,
    /// Set adapter visibility.
    Discoverable { state: Switch },
    /// Set whether the adapter accepts pairing requests.
    Pairable { state: Switch },
}

#[derive(Clone, Copy, ValueEnum)]
pub(super) enum Switch {
    On,
    Off,
}

impl Switch {
    pub(super) const fn enabled(self) -> bool {
        matches!(self, Self::On)
    }
}
