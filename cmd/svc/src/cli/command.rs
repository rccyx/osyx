use crate::{
    journal,
    model::{Action, Kind},
};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about)]
pub struct Cli {
    #[arg(long, global = true)]
    pub user: bool,
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand)]
pub enum Command {
    #[command(flatten)]
    Inspect(Inspect),
    #[command(flatten)]
    Change(Change),
    DaemonReload,
    Logs(journal::Query),
}

#[derive(Subcommand)]
pub enum Inspect {
    List {
        #[arg(long = "type", value_enum, default_value = "service")]
        kind: Kind,
        #[arg(long)]
        state: Option<String>,
    },
    Failed,
    Timers,
    Status {
        unit: String,
    },
    Stats {
        unit: String,
    },
    Deps {
        unit: String,
    },
    Cat {
        unit: String,
    },
}

#[derive(Subcommand)]
pub enum Change {
    Start {
        unit: String,
    },
    Stop {
        unit: String,
    },
    Restart {
        unit: String,
    },
    Reload {
        unit: String,
    },
    Enable {
        unit: String,
        #[arg(long)]
        now: bool,
    },
    Disable {
        unit: String,
        #[arg(long)]
        now: bool,
    },
    Mask {
        unit: String,
    },
    Unmask {
        unit: String,
    },
    ResetFailed {
        unit: String,
    },
}

pub struct Operation {
    pub unit: String,
    pub action: Action,
}

impl Change {
    pub fn operation(self) -> Operation {
        let (unit, action) = match self {
            Self::Start { unit } => (unit, Action::Start),
            Self::Stop { unit } => (unit, Action::Stop),
            Self::Restart { unit } => (unit, Action::Restart),
            Self::Reload { unit } => (unit, Action::Reload),
            Self::Enable { unit, now: true } => {
                (unit, Action::EnableNow)
            }
            Self::Enable { unit, now: false } => {
                (unit, Action::Enable)
            }
            Self::Disable { unit, now: true } => {
                (unit, Action::DisableNow)
            }
            Self::Disable { unit, now: false } => {
                (unit, Action::Disable)
            }
            Self::Mask { unit } => (unit, Action::Mask),
            Self::Unmask { unit } => (unit, Action::Unmask),
            Self::ResetFailed { unit } => (unit, Action::ResetFailed),
        };
        Operation { unit, action }
    }
}
